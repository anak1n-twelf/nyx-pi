let nyxBluetoothScan = [];
let nyxBluetoothBusy = false;


/* ----------------------------------------------------------
   Helpers
---------------------------------------------------------- */

function escapeNyx(value) {
    const div = document.createElement("div");
    div.textContent = String(value ?? "");
    return div.innerHTML;
}


function logicalBluetoothName(name) {

    if (!name) {
        return "Unknown Bluetooth Device";
    }

    return name
        .replace(/\s+(3\.0|5\.0)\s+KB$/i, "")
        .trim();
}


function bluetoothMode(name) {

    if (/5\.0/i.test(name || "")) {
        return "Bluetooth 5.0";
    }

    if (/3\.0/i.test(name || "")) {
        return "Bluetooth 3.0";
    }

    return "";
}


function deviceScore(device) {

    let score = 0;

    if (device.connected) score += 10000;
    if (device.paired) score += 5000;
    if (device.bonded) score += 4000;

    if (/5\.0/i.test(device.name || "")) {
        score += 2000;
    }

    if (/3\.0/i.test(device.name || "")) {
        score += 1000;
    }

    score += device.rssi ?? -999;

    return score;
}


function dedupeBluetoothDevices(devices) {

    const map = new Map();


    for (const device of devices || []) {

        /*
         * Ignore anonymous advertisements.
         * Keep anonymous devices only when actually paired.
         */
        if (
            !device.name &&
            !device.paired &&
            !device.bonded &&
            !device.connected
        ) {
            continue;
        }


        const key =
            logicalBluetoothName(
                device.name
            ).toLowerCase();


        const existing =
            map.get(key);


        if (
            !existing ||
            deviceScore(device) >
            deviceScore(existing)
        ) {
            map.set(
                key,
                device
            );
        }
    }


    return [...map.values()];
}


/* ----------------------------------------------------------
   Render
---------------------------------------------------------- */

function renderBluetoothDevices(devices) {

    const container =
        document.getElementById(
            "bluetoothDevices"
        );


    if (!container) {
        return;
    }


    const list =
        dedupeBluetoothDevices(
            devices
        );


    if (!list.length) {

        container.innerHTML = `
            <div class="placeholder">

                <div class="placeholder-title">
                    No Bluetooth devices
                </div>

                <div class="placeholder-text">
                    Put a Bluetooth keyboard or mouse
                    in pairing mode and select Scan for devices.
                </div>

            </div>
        `;

        return;
    }


    container.innerHTML =
        list.map(device => {

            const name =
                logicalBluetoothName(
                    device.name
                );


            const mode =
                bluetoothMode(
                    device.name
                );


            const signal =
                device.rssi !== null &&
                device.rssi !== undefined
                    ? `${device.rssi} dBm`
                    : "";


            let state = "";

            if (device.connected) {

                state = `
                    <span class="state-active">
                        ● Connected
                    </span>
                `;

            } else if (device.paired || device.bonded) {

                state = `
                    <span class="bt-mode">
                        Paired
                    </span>
                `;
            }


            let actions = "";


            /*
             * NEW DEVICE
             */
            if (
                !device.paired &&
                !device.bonded
            ) {

                actions += `
                    <button
                        class="action-small"
                        onclick="pairBluetoothDevice('${device.mac}')">

                        Pair

                    </button>
                `;
            }


            /*
             * PAIRED BUT DISCONNECTED
             */
            if (
                (device.paired || device.bonded) &&
                !device.connected
            ) {

                actions += `
                    <button
                        class="action-small"
                        onclick="connectBluetoothDevice('${device.mac}')">

                        Connect

                    </button>
                `;
            }


            /*
             * CONNECTED
             */
            if (device.connected) {

                actions += `
                    <button
                        class="action-small secondary"
                        onclick="disconnectBluetoothDevice('${device.mac}')">

                        Disconnect

                    </button>
                `;
            }


            /*
             * KNOWN DEVICE
             */
            if (
                device.paired ||
                device.bonded
            ) {

                actions += `
                    <button
                        class="action-small danger"
                        onclick="forgetBluetoothDevice('${device.mac}')">

                        Forget

                    </button>
                `;
            }


            return `
                <div class="device-row">

                    <div>

                        <div class="device-name">

                            ${escapeNyx(name)}

                            ${
                                mode
                                ? `
                                    <span class="bt-mode">
                                        ${escapeNyx(mode)}
                                    </span>
                                  `
                                : ""
                            }

                            ${state}

                        </div>


                        <div class="device-meta">

                            ${escapeNyx(device.mac)}

                            ${
                                signal
                                ? " · " + escapeNyx(signal)
                                : ""
                            }

                        </div>

                    </div>


                    <div class="row-actions">
                        ${actions}
                    </div>

                </div>
            `;

        }).join("");
}


/* ----------------------------------------------------------
   Controller status + paired devices
---------------------------------------------------------- */

async function loadBluetoothPage() {

    if (nyxBluetoothBusy) {
        return;
    }


    try {

        const response =
            await fetch(
                "/api/bluetooth/status",
                {
                    cache: "no-store"
                }
            );


        const data =
            await response.json();


        const powered =
            document.getElementById(
                "btPowered"
            );


        const pairable =
            document.getElementById(
                "btPairable"
            );


        const discoverable =
            document.getElementById(
                "btDiscoverable"
            );


        if (powered) {

            powered.innerHTML =
                data.powered
                    ? '<span class="good">● On</span>'
                    : "Off";
        }


        if (pairable) {

            pairable.textContent =
                data.pairable
                    ? "Enabled"
                    : "Disabled";
        }


        if (discoverable) {

            discoverable.textContent =
                data.discoverable
                    ? "Visible"
                    : "Hidden";
        }


        /*
         * Status returns persistent paired/bonded devices.
         */
        renderBluetoothDevices(
            data.devices || []
        );

    }

    catch(error) {

        console.error(
            "Bluetooth status error:",
            error
        );
    }
}


/* ----------------------------------------------------------
   Live scan
---------------------------------------------------------- */

async function scanBluetoothDevices() {

    if (nyxBluetoothBusy) {
        return;
    }


    nyxBluetoothBusy = true;


    const container =
        document.getElementById(
            "bluetoothDevices"
        );


    if (container) {

        container.innerHTML = `
            <div class="placeholder">

                <div class="placeholder-title">
                    Scanning…
                </div>

                <div class="placeholder-text">
                    Looking for nearby Bluetooth devices.
                    Keep the device in pairing mode.
                </div>

            </div>
        `;
    }


    try {

        const response =
            await fetch(
                "/api/bluetooth/scan",
                {
                    method: "POST",
                    cache: "no-store"
                }
            );


        const data =
            await response.json();


        nyxBluetoothScan =
            data.devices || [];


        /*
         * This is ONLY the current live scan.
         */
        renderBluetoothDevices(
            nyxBluetoothScan
        );

    }

    catch(error) {

        console.error(
            "Bluetooth scan failed:",
            error
        );

    }

    finally {

        nyxBluetoothBusy = false;
    }
}


/* ----------------------------------------------------------
   Generic MAC action
---------------------------------------------------------- */

async function bluetoothAction(
    action,
    mac
) {

    const response =
        await fetch(
            `/api/bluetooth/${action}`,
            {
                method: "POST",

                headers: {
                    "Content-Type":
                        "application/json"
                },

                body:
                    JSON.stringify({
                        mac
                    })
            }
        );


    return await response.json();
}


/* ----------------------------------------------------------
   Pair
---------------------------------------------------------- */


async function getBluetoothStatus() {

    const response =
        await fetch(
            "/api/bluetooth/status",
            {
                cache: "no-store"
            }
        );

    return await response.json();
}


async function refreshBluetoothAfterAction(
    mac,
    desiredState = null,
    attempts = 12
) {

    /*
     * This is NOT a global auto-refresh.
     *
     * It only runs immediately after Pair / Connect /
     * Disconnect / Forget.
     *
     * Scan results therefore remain untouched while
     * the user is choosing a device.
     */

    for (let i = 0; i < attempts; i++) {

        try {

            const data =
                await getBluetoothStatus();

            const devices =
                data.devices || [];


            const device =
                devices.find(
                    item =>
                        item.mac?.toUpperCase() ===
                        mac.toUpperCase()
                );


            /*
             * Pair:
             * wait until BlueZ reports the device
             * as paired/bonded.
             */
            if (desiredState === "paired") {

                if (
                    device &&
                    (
                        device.paired ||
                        device.bonded
                    )
                ) {

                    renderBluetoothDevices(
                        devices
                    );

                    return device;
                }
            }


            /*
             * Connected
             */
            else if (
                desiredState === "connected"
            ) {

                if (
                    device &&
                    device.connected
                ) {

                    renderBluetoothDevices(
                        devices
                    );

                    return device;
                }
            }


            /*
             * Disconnected
             */
            else if (
                desiredState === "disconnected"
            ) {

                if (
                    device &&
                    !device.connected
                ) {

                    renderBluetoothDevices(
                        devices
                    );

                    return device;
                }
            }


            /*
             * Forgotten
             */
            else if (
                desiredState === "forgotten"
            ) {

                if (!device) {

                    renderBluetoothDevices(
                        devices
                    );

                    return null;
                }
            }


            /*
             * Last attempt: show whatever BlueZ
             * currently reports.
             */
            if (i === attempts - 1) {

                renderBluetoothDevices(
                    devices
                );

                return device || null;
            }


        } catch(error) {

            console.error(
                "Bluetooth action refresh:",
                error
            );
        }


        await new Promise(
            resolve =>
                setTimeout(
                    resolve,
                    500
                )
        );
    }
}


async function pairBluetoothDevice(mac) {

    if (nyxBluetoothBusy) {
        return;
    }


    nyxBluetoothBusy = true;


    try {

        const result =
            await bluetoothAction(
                "pair",
                mac
            );


        if (!result.ok) {

            console.error(
                result.output,
                result.error
            );

            alert(
                result.error ||
                result.output ||
                "Bluetooth pairing failed."
            );

            return;
        }


        /*
         * Pairing succeeded.
         *
         * BlueZ may need another moment to expose
         * Paired/Bonded/Connected through /status.
         */
        const device =
            await refreshBluetoothAfterAction(
                mac,
                "paired",
                14
            );


        /*
         * If paired but not connected yet,
         * give BlueZ a little more time.
         */
        if (
            device &&
            !device.connected
        ) {

            await refreshBluetoothAfterAction(
                mac,
                "connected",
                8
            );
        }


    } finally {

        nyxBluetoothBusy = false;
    }
}


async function connectBluetoothDevice(mac) {

    if (nyxBluetoothBusy) {
        return;
    }


    nyxBluetoothBusy = true;


    try {

        const result =
            await bluetoothAction(
                "connect",
                mac
            );


        if (!result.ok) {

            alert(
                result.error ||
                result.output ||
                "Bluetooth connection failed."
            );

            return;
        }


        await refreshBluetoothAfterAction(
            mac,
            "connected",
            12
        );


    } finally {

        nyxBluetoothBusy = false;
    }
}


async function disconnectBluetoothDevice(mac) {

    if (nyxBluetoothBusy) {
        return;
    }


    nyxBluetoothBusy = true;


    try {

        const result =
            await bluetoothAction(
                "disconnect",
                mac
            );


        if (!result.ok) {

            alert(
                result.error ||
                result.output ||
                "Bluetooth disconnect failed."
            );

            return;
        }


        await refreshBluetoothAfterAction(
            mac,
            "disconnected",
            12
        );


    } finally {

        nyxBluetoothBusy = false;
    }
}


async function forgetBluetoothDevice(mac) {

    if (
        !confirm(
            "Forget this Bluetooth device?"
        )
    ) {
        return;
    }


    if (nyxBluetoothBusy) {
        return;
    }


    nyxBluetoothBusy = true;


    try {

        const result =
            await bluetoothAction(
                "forget",
                mac
            );


        if (!result.ok) {

            alert(
                result.error ||
                result.output ||
                "Could not forget Bluetooth device."
            );

            return;
        }


        await refreshBluetoothAfterAction(
            mac,
            "forgotten",
            10
        );


    } finally {

        nyxBluetoothBusy = false;
    }
}


/*
 * Intentionally NO global setInterval().
 *
 * Scan results stay on screen until:
 *
 *   Pair
 *   Connect
 *   Disconnect
 *   Forget
 *   Scan again
 *   Leave/re-enter Bluetooth
 */
