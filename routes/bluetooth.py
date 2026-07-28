from fastapi import APIRouter
from pydantic import BaseModel

from services import bluetooth as bt


router = APIRouter(
    prefix="/api/bluetooth",
    tags=["bluetooth"],
)


class MacRequest(BaseModel):
    mac: str


@router.get("/status")
def status():

    return {
        **bt.controller_info(),
        "devices":
            bt.paired_devices(),
    }


@router.post("/scan")
def scan():

    return {
        **bt.controller_info(),

        "scan_active": True,

        "devices":
            bt.scan_live(10),
    }


@router.post("/pair")
def pair(
    req: MacRequest,
):

    code, output, error = (
        bt.pair(
            req.mac
        )
    )

    return {
        "ok":
            code == 0,

        "output":
            output,

        "error":
            error,
    }


@router.post("/connect")
def connect(
    req: MacRequest,
):

    code, output, error = (
        bt.connect(
            req.mac
        )
    )

    return {
        "ok": code == 0,
        "output": output,
        "error": error,
    }


@router.post("/disconnect")
def disconnect(
    req: MacRequest,
):

    code, output, error = (
        bt.disconnect(
            req.mac
        )
    )

    return {
        "ok": code == 0,
        "output": output,
        "error": error,
    }


@router.post("/forget")
def forget(
    req: MacRequest,
):

    code, output, error = (
        bt.forget(
            req.mac
        )
    )

    return {
        "ok": code == 0,
        "output": output,
        "error": error,
    }
