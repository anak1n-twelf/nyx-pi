function displayId(id) {
    return document.getElementById(id);
}


function displayText(id, value) {
    const node = displayId(id);

    if (!node) {
        return;
    }

    node.textContent =
        value === null
        || value === undefined
        || value === ""
            ? "—"
            : String(value);
}


async function displayFetch(
    url,
    options = {}
) {
    const response =
        await fetch(
            url,
            {
                cache: "no-store",
                ...options,
            }
        );

    const payload =
        await response.json();

    if (!response.ok) {
        throw new Error(
            payload.detail
            || payload.error
            || "Display request failed"
        );
    }

    return payload;
}


window.loadDisplayPage =
async function loadDisplayPage() {

    try {

        const [
            info,
            overview,
        ] = await Promise.all([
            displayFetch(
                "/api/display/info"
            ),
            displayFetch(
                "/api/overview"
            ),
        ]);


        displayText(
            "displayPanel",
            info.panel
        );

        displayText(
            "displayResolution",
            info.resolution
        );

        displayText(
            "displayTransport",
            info.transport
        );

        displayText(
            "displayDriver",
            info.driver
        );

        displayText(
            "displayFramebuffer",
            info.framebuffer
        );

        displayText(
            "displayBpp",
            info.bpp === "Unknown"
                ? "Unknown"
                : `${info.bpp}-bit`
        );

        displayText(
            "displayStride",
            info.stride === "Unknown"
                ? "Unknown"
                : `${info.stride} bytes`
        );

        displayText(
            "displayOverlay",
            info.overlay
        );


        const pill =
            displayId(
                "displayStatusPill"
            );

        if (pill) {

            pill.classList.toggle(
                "active",
                info.active
            );

            pill.innerHTML =
                `<span></span>${
                    info.active
                        ? "Active"
                        : "Stopped"
                }`;
        }


        displayText(
            "displayHeroSub",
            `${info.panel} · ${info.resolution} · ${info.transport}`
        );


        const n =
            overview.network || {};

        const s =
            overview.system || {};

        const services =
            overview.services || {};

        const bt =
            overview.bluetooth || {};


        displayText(
            "displayPreviewIp",
            n.ipv4
        );

        displayText(
            "displayPreviewWifi",
            `${n.ssid || "No Wi-Fi"}${
                n.signal_dbm !== null
                && n.signal_dbm !== undefined
                    ? ` · ${n.signal_dbm} dBm`
                    : ""
            }`
        );


        displayText(
            "displayPreviewSsh",
            services.ssh
                ? "Ready"
                : "Offline"
        );


        const btValue =
            bt.connected_names
            && bt.connected_names.length
                ? bt.connected_names[0]
                : (
                    bt.connected_count
                        ? `${bt.connected_count} connected`
                        : (
                            bt.powered
                                ? "On"
                                : "Off"
                        )
                );

        displayText(
            "displayPreviewBt",
            btValue
        );


        displayText(
            "displayPreviewTemp",
            s.temperature_c === null
            || s.temperature_c === undefined
                ? "—"
                : `${s.temperature_c}°C`
        );


        displayText(
            "displayPreviewMemory",
            s.ram_percent === undefined
                ? "—"
                : `${s.ram_percent}%`
        );


        const previewOnline =
            displayId(
                "displayPreviewOnline"
            );

        if (previewOnline) {

            const online =
                n.connected
                || (
                    n.ipv4
                    && n.ipv4 !== "No IP"
                );

            previewOnline.classList.toggle(
                "offline",
                !online
            );

            previewOnline.innerHTML =
                `<span></span>${
                    online
                        ? "ONLINE"
                        : "OFFLINE"
                }`;
        }

    }

    catch(error) {

        console.error(
            "Display page:",
            error
        );

        displayText(
            "displayHeroSub",
            `Could not load display information: ${error.message}`
        );
    }
};


window.displayAction =
async function displayAction(
    action
) {
    try {

        const result =
            await displayFetch(
                "/api/display/control",
                {
                    method: "POST",

                    headers: {
                        "Content-Type":
                            "application/json"
                    },

                    body:
                        JSON.stringify({
                            action
                        })
                }
            );


        if (!result.ok) {
            throw new Error(
                result.error
                || "Display action failed"
            );
        }


        setTimeout(
            loadDisplayPage,
            action === "stop"
                ? 400
                : 900
        );

    }

    catch(error) {

        alert(
            `Display: ${error.message}`
        );
    }
};
