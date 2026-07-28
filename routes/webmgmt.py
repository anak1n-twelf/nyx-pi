from pydantic import BaseModel, Field
from fastapi import APIRouter

from services import webmgmt


router = APIRouter(
    tags=["web-management"]
)


class WifiConnectRequest(BaseModel):
    ssid: str = Field(
        min_length=1,
        max_length=32,
    )

    password: str | None = Field(
        default=None,
        max_length=128,
    )


@router.get("/api/overview")
def overview():
    return webmgmt.overview()


@router.get("/api/network/status")
def network_status():
    return webmgmt.network_status()


@router.post("/api/network/scan")
def network_scan():
    return webmgmt.live_scan()


@router.post("/api/network/connect")
def network_connect(
    request: WifiConnectRequest,
):
    return webmgmt.connect_wifi(
        request.ssid,
        request.password,
    )
