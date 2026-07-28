import asyncio
import fcntl
import ipaddress
import json
import os
import pty
import signal
import struct
import subprocess
import termios
from urllib.parse import urlparse

from fastapi import APIRouter, WebSocket, WebSocketDisconnect


router = APIRouter(
    tags=["terminal"]
)


HOME = "/home/nyx"


def client_address(
    websocket: WebSocket,
) -> str | None:

    forwarded = websocket.headers.get(
        "x-forwarded-for"
    )

    if forwarded:
        return (
            forwarded
            .split(",", 1)[0]
            .strip()
        )

    if websocket.client:
        return websocket.client.host

    return None


def client_allowed(
    websocket: WebSocket,
) -> bool:

    address = client_address(
        websocket
    )

    if not address:
        return False

    try:
        ip = ipaddress.ip_address(
            address
        )

    except ValueError:
        return False

    return (
        ip.is_private
        or ip.is_loopback
        or ip.is_link_local
    )


def origin_allowed(
    websocket: WebSocket,
) -> bool:

    origin = websocket.headers.get(
        "origin"
    )

    #
    # Local CLI test clients won't send Origin.
    #
    if not origin:
        address = client_address(
            websocket
        )

        try:
            ip = ipaddress.ip_address(
                address or ""
            )

            return ip.is_loopback

        except ValueError:
            return False


    host = websocket.headers.get(
        "host",
        "",
    )


    try:
        parsed = urlparse(
            origin
        )

        return parsed.netloc == host

    except Exception:
        return False


def set_terminal_size(
    master_fd: int,
    process: subprocess.Popen,
    rows: int,
    cols: int,
) -> None:

    rows = max(
        5,
        min(int(rows), 200),
    )

    cols = max(
        20,
        min(int(cols), 400),
    )


    size = struct.pack(
        "HHHH",
        rows,
        cols,
        0,
        0,
    )


    fcntl.ioctl(
        master_fd,
        termios.TIOCSWINSZ,
        size,
    )


    try:
        os.killpg(
            process.pid,
            signal.SIGWINCH,
        )

    except ProcessLookupError:
        pass


@router.websocket(
    "/ws/terminal"
)
async def terminal_socket(
    websocket: WebSocket,
):

    #
    # Basic LAN + same-origin restriction.
    #
    if not client_allowed(
        websocket
    ):
        await websocket.close(
            code=1008
        )
        return


    if not origin_allowed(
        websocket
    ):
        await websocket.close(
            code=1008
        )
        return


    await websocket.accept()


    master_fd = None
    slave_fd = None
    process = None


    try:

        master_fd, slave_fd = (
            pty.openpty()
        )


        env = os.environ.copy()

        env.update(
            {
                "HOME": HOME,
                "USER": "nyx",
                "LOGNAME": "nyx",
                "SHELL": "/bin/bash",
                "TERM": "xterm-256color",
                "COLORTERM": "truecolor",
            }
        )


        process = subprocess.Popen(
            [
                "/bin/bash",
                "-l",
            ],

            stdin=slave_fd,
            stdout=slave_fd,
            stderr=slave_fd,

            cwd=HOME,
            env=env,

            start_new_session=True,
            close_fds=True,
        )


        os.close(
            slave_fd
        )

        slave_fd = None


        set_terminal_size(
            master_fd,
            process,
            rows=30,
            cols=100,
        )


        async def send_output():

            while True:

                try:

                    data = await asyncio.to_thread(
                        os.read,
                        master_fd,
                        4096,
                    )

                except OSError:
                    break


                if not data:
                    break


                try:

                    await websocket.send_bytes(
                        data
                    )

                except Exception:
                    break


        async def receive_input():

            while True:

                message = (
                    await websocket.receive()
                )


                if (
                    message["type"]
                    ==
                    "websocket.disconnect"
                ):
                    break


                raw_text = message.get(
                    "text"
                )


                raw_bytes = message.get(
                    "bytes"
                )


                if raw_bytes:

                    try:
                        os.write(
                            master_fd,
                            raw_bytes,
                        )

                    except OSError:
                        break

                    continue


                if raw_text is None:
                    continue


                try:

                    payload = json.loads(
                        raw_text
                    )

                except json.JSONDecodeError:

                    #
                    # Also allow plain WS text.
                    #
                    try:
                        os.write(
                            master_fd,
                            raw_text.encode(),
                        )

                    except OSError:
                        break

                    continue


                kind = payload.get(
                    "type"
                )


                if kind == "input":

                    data = payload.get(
                        "data",
                        "",
                    )


                    if not isinstance(
                        data,
                        str,
                    ):
                        continue


                    try:

                        os.write(
                            master_fd,
                            data.encode(
                                "utf-8"
                            ),
                        )

                    except OSError:
                        break


                elif kind == "resize":

                    cols = payload.get(
                        "cols",
                        100,
                    )

                    rows = payload.get(
                        "rows",
                        30,
                    )


                    try:

                        set_terminal_size(
                            master_fd,
                            process,
                            rows,
                            cols,
                        )

                    except Exception:
                        pass


        output_task = (
            asyncio.create_task(
                send_output()
            )
        )


        input_task = (
            asyncio.create_task(
                receive_input()
            )
        )


        done, pending = (
            await asyncio.wait(
                {
                    output_task,
                    input_task,
                },
                return_when=(
                    asyncio.FIRST_COMPLETED
                ),
            )
        )


        for task in pending:

            task.cancel()


        await asyncio.gather(
            *pending,
            return_exceptions=True,
        )


    except WebSocketDisconnect:
        pass


    except Exception as exc:

        try:

            await websocket.send_text(
                f"\r\n[NYX terminal error: {exc}]\r\n"
            )

        except Exception:
            pass


    finally:

        #
        # Close PTY first. This also releases
        # a blocked os.read().
        #
        if master_fd is not None:

            try:
                os.close(
                    master_fd
                )

            except OSError:
                pass


        if slave_fd is not None:

            try:
                os.close(
                    slave_fd
                )

            except OSError:
                pass


        #
        # Kill entire shell process group,
        # including programs launched inside it.
        #
        if process is not None:

            try:

                os.killpg(
                    process.pid,
                    signal.SIGHUP,
                )

            except ProcessLookupError:
                pass


            try:

                await asyncio.to_thread(
                    process.wait,
                    2,
                )

            except Exception:

                try:

                    os.killpg(
                        process.pid,
                        signal.SIGKILL,
                    )

                except ProcessLookupError:
                    pass
