let nyxTerminal = null;
let nyxTerminalFit = null;
let nyxTerminalSocket = null;
let nyxTerminalResizeObserver = null;
let nyxTerminalInitialized = false;


function nyxTerminalStatus(
    state,
    label
) {

    const dot =
        document.getElementById(
            "terminalStatusDot"
        );

    const text =
        document.getElementById(
            "terminalStatus"
        );


    if (dot) {

        dot.className =
            "terminal-status-dot "
            + state;
    }


    if (text) {

        text.textContent =
            label;
    }
}


function nyxTerminalVisible() {

    const page =
        document.getElementById(
            "page-terminal"
        );


    if (!page) {
        return false;
    }


    return Boolean(
        page.offsetWidth
        ||
        page.offsetHeight
        ||
        page.getClientRects().length
    );
}


function nyxTerminalUrl() {

    const protocol =
        window.location.protocol
        === "https:"
            ? "wss:"
            : "ws:";


    return (
        protocol
        + "//"
        + window.location.host
        + "/ws/terminal"
    );
}


function fitNyxTerminal() {

    if (
        !nyxTerminal
        ||
        !nyxTerminalFit
    ) {
        return;
    }


    if (!nyxTerminalVisible()) {
        return;
    }


    try {

        nyxTerminalFit.fit();

    }

    catch(error) {

        console.debug(
            "Terminal fit:",
            error
        );
    }


    sendNyxTerminalSize();
}


function sendNyxTerminalSize() {

    if (
        !nyxTerminal
        ||
        !nyxTerminalSocket
        ||
        nyxTerminalSocket.readyState
            !== WebSocket.OPEN
    ) {
        return;
    }


    nyxTerminalSocket.send(
        JSON.stringify(
            {
                type: "resize",
                cols: nyxTerminal.cols,
                rows: nyxTerminal.rows,
            }
        )
    );
}


function createNyxTerminal() {

    if (nyxTerminalInitialized) {
        return true;
    }


    const mount =
        document.getElementById(
            "terminalMount"
        );


    if (!mount) {
        return false;
    }


    if (
        typeof window.Terminal
        === "undefined"
    ) {

        console.error(
            "xterm.js did not load"
        );

        nyxTerminalStatus(
            "error",
            "xterm load error"
        );

        return false;
    }


    const FitConstructor =
        window.FitAddon
        &&
        (
            window.FitAddon.FitAddon
            ||
            window.FitAddon
        );


    if (!FitConstructor) {

        console.error(
            "xterm FitAddon did not load"
        );

        nyxTerminalStatus(
            "error",
            "FitAddon load error"
        );

        return false;
    }


    nyxTerminal =
        new window.Terminal(
            {
                cursorBlink: true,

                cursorStyle:
                    "block",

                convertEol:
                    false,

                fontFamily:
                    '"JetBrains Mono", '
                    + '"Cascadia Code", '
                    + '"SFMono-Regular", '
                    + 'Consolas, monospace',

                fontSize:
                    13,

                lineHeight:
                    1.15,

                letterSpacing:
                    0,

                scrollback:
                    5000,

                allowTransparency:
                    true,

                theme: {
                    background:
                        "#0c1017",

                    foreground:
                        "#d8dee9",

                    cursor:
                        "#5de1be",

                    cursorAccent:
                        "#0c1017",

                    selectionBackground:
                        "rgba(93,225,190,.25)",

                    black:
                        "#1c232d",

                    red:
                        "#e06c75",

                    green:
                        "#5de1be",

                    yellow:
                        "#e5c07b",

                    blue:
                        "#61afef",

                    magenta:
                        "#c678dd",

                    cyan:
                        "#56b6c2",

                    white:
                        "#d8dee9",

                    brightBlack:
                        "#697586",

                    brightRed:
                        "#ff7a85",

                    brightGreen:
                        "#75f0ce",

                    brightYellow:
                        "#ffd48a",

                    brightBlue:
                        "#79beff",

                    brightMagenta:
                        "#d993ed",

                    brightCyan:
                        "#72d3dd",

                    brightWhite:
                        "#ffffff",
                },
            }
        );


    nyxTerminalFit =
        new FitConstructor();


    nyxTerminal.loadAddon(
        nyxTerminalFit
    );


    nyxTerminal.open(
        mount
    );


    nyxTerminal.onData(
        data => {

            if (
                nyxTerminalSocket
                &&
                nyxTerminalSocket.readyState
                    === WebSocket.OPEN
            ) {

                nyxTerminalSocket.send(
                    JSON.stringify(
                        {
                            type:
                                "input",

                            data:
                                data,
                        }
                    )
                );
            }
        }
    );


    nyxTerminal.onResize(
        () => {

            sendNyxTerminalSize();

        }
    );


    nyxTerminalResizeObserver =
        new ResizeObserver(
            () => {

                if (
                    nyxTerminalVisible()
                ) {

                    requestAnimationFrame(
                        fitNyxTerminal
                    );
                }
            }
        );


    nyxTerminalResizeObserver.observe(
        mount
    );


    nyxTerminalInitialized =
        true;


    setTimeout(
        fitNyxTerminal,
        80
    );


    return true;
}


function connectNyxTerminal() {

    if (
        !createNyxTerminal()
    ) {
        return;
    }


    if (
        nyxTerminalSocket
        &&
        (
            nyxTerminalSocket.readyState
                === WebSocket.OPEN
            ||
            nyxTerminalSocket.readyState
                === WebSocket.CONNECTING
        )
    ) {

        fitNyxTerminal();

        nyxTerminal.focus();

        return;
    }


    nyxTerminalStatus(
        "connecting",
        "Connecting…"
    );


    const socket =
        new WebSocket(
            nyxTerminalUrl()
        );


    socket.binaryType =
        "arraybuffer";


    nyxTerminalSocket =
        socket;


    socket.onopen =
        () => {

            if (
                nyxTerminalSocket
                !== socket
            ) {
                return;
            }


            nyxTerminalStatus(
                "connected",
                "Connected"
            );


            setTimeout(
                () => {

                    fitNyxTerminal();

                    nyxTerminal.focus();

                },
                70
            );
        };


    socket.onmessage =
        event => {

            if (
                nyxTerminalSocket
                !== socket
            ) {
                return;
            }


            if (
                event.data
                instanceof ArrayBuffer
            ) {

                nyxTerminal.write(
                    new Uint8Array(
                        event.data
                    )
                );

                return;
            }


            nyxTerminal.write(
                String(
                    event.data
                )
            );
        };


    socket.onerror =
        error => {

            console.error(
                "NYX terminal WebSocket:",
                error
            );


            nyxTerminalStatus(
                "error",
                "Connection error"
            );
        };


    socket.onclose =
        event => {

            if (
                nyxTerminalSocket
                === socket
            ) {

                nyxTerminalSocket =
                    null;


                nyxTerminalStatus(
                    "disconnected",
                    "Disconnected"
                );
            }
        };
}


function disconnectNyxTerminal() {

    if (
        nyxTerminalSocket
    ) {

        try {

            nyxTerminalSocket.close(
                1000,
                "User disconnected"
            );

        }

        catch(error) {

            console.debug(
                error
            );
        }
    }


    nyxTerminalSocket =
        null;


    nyxTerminalStatus(
        "disconnected",
        "Disconnected"
    );
}


function newNyxTerminalSession() {

    disconnectNyxTerminal();


    if (nyxTerminal) {

        nyxTerminal.reset();

        nyxTerminal.clear();
    }


    setTimeout(
        () => {

            connectNyxTerminal();

        },
        200
    );
}


function activateNyxTerminalPage() {

    if (!nyxTerminalVisible()) {
        return;
    }


    if (!nyxTerminalInitialized) {

        createNyxTerminal();

    }


    setTimeout(
        () => {

            fitNyxTerminal();

            connectNyxTerminal();

        },
        70
    );
}


/*
 * We intentionally don't modify dashboard.js.
 *
 * Watch page visibility instead so Terminal remains
 * modular and independent of the navigation code.
 */

document.addEventListener(
    "DOMContentLoaded",
    () => {

        const page =
            document.getElementById(
                "page-terminal"
            );


        if (!page) {
            return;
        }


        const observer =
            new MutationObserver(
                () => {

                    if (
                        nyxTerminalVisible()
                    ) {

                        activateNyxTerminalPage();
                    }
                }
            );


        observer.observe(
            page,
            {
                attributes:
                    true,

                attributeFilter:
                    [
                        "class",
                        "style"
                    ],
            }
        );


        /*
         * Also catch navigation implementations
         * where a parent changes instead.
         */
        document
            .querySelectorAll(
                ".nav-item"
            )
            .forEach(
                item => {

                    if (
                        item.textContent
                            .trim()
                            .toLowerCase()
                        === "terminal"
                    ) {

                        item.addEventListener(
                            "click",
                            () => {

                                setTimeout(
                                    activateNyxTerminalPage,
                                    80
                                );
                            }
                        );
                    }
                }
            );


        window.addEventListener(
            "hashchange",
            () => {

                if (
                    window.location.hash
                        .toLowerCase()
                        .includes(
                            "terminal"
                        )
                ) {

                    setTimeout(
                        activateNyxTerminalPage,
                        80
                    );
                }
            }
        );


        window.addEventListener(
            "resize",
            () => {

                requestAnimationFrame(
                    fitNyxTerminal
                );
            }
        );


        /*
         * Browser loaded directly on #terminal.
         */
        if (
            nyxTerminalVisible()
        ) {

            activateNyxTerminalPage();
        }
    }
);
