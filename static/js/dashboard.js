let nyxOverview = null;
let selectedWifi = null;


function byId(id) {
    return document.getElementById(id);
}


function text(id, value) {
    const node = byId(id);

    if (node) {
        node.textContent =
            value === null ||
            value === undefined ||
            value === ""
                ? "—"
                : String(value);
    }
}


function dot(id, tone) {
    const node = byId(id);

    if (!node) {
        return;
    }

    node.className =
        "status-mini-dot "
        + (
            tone === "green"
                ? "dot-green"
                : tone === "orange"
                    ? "dot-orange"
                    : "dot-gray"
        );
}


function escapeHtml(value) {
    const div = document.createElement("div");
    div.textContent = String(value ?? "");
    return div.innerHTML;
}


async function fetchJson(url, options = {}) {
    const response =
        await fetch(
            url,
            {
                cache: "no-store",
                ...options,
            }
        );

    if (!response.ok) {
        throw new Error(
            `${response.status} ${response.statusText}`
        );
    }

    return await response.json();
}


/* ==========================================================
   NAVIGATION
   ========================================================== */

function showPage(name) {

    document
        .querySelectorAll(".page")
        .forEach(
            page => page.classList.remove("active")
        );


    document
        .querySelectorAll(".nav-item")
        .forEach(
            item => item.classList.remove("active")
        );


    const page =
        byId(`page-${name}`);

    if (page) {
        page.classList.add("active");
    }


    const nav =
        document.querySelector(
            `.nav-item[data-page="${name}"]`
        );

    if (nav) {
        nav.classList.add("active");
    }


    history.replaceState(
        null,
        "",
        `#${name}`
    );


    if (name === "overview") {
        loadOverview();
    }

    else if (name === "network") {
        loadNetworkPage();
    }

    else if (name === "bluetooth") {
        if (
            typeof loadBluetoothPage
            === "function"
        ) {
            loadBluetoothPage();
        }
    }

    else if (name === "terminal") {
        if (
            typeof activateNyxTerminalPage
            === "function"
        ) {
            setTimeout(
                activateNyxTerminalPage,
                80
            );
        }
    }

    else if (name === "display") {
        if (
            typeof loadDisplayPage
            === "function"
        ) {
            loadDisplayPage();
        }
    }

    else if (name === "system") {
        loadSystemPage();
    }
}


/* ==========================================================
   OVERVIEW
   ========================================================== */

async function loadOverview() {

    try {

        const data =
            await fetchJson(
                "/api/overview"
            );

        nyxOverview = data;

        const d = data.device;
        const s = data.system;
        const n = data.network;
        const bt = data.bluetooth;
        const dp = data.display;
        const r = data.recovery;
        const sv = data.services;


        text(
            "overviewLede",
            `${d.model} · Uptime ${d.uptime}`
        );

        text(
            "heroName",
            d.display_name
        );

        text(
            "heroSub",
            `${d.model} · Uptime ${d.uptime}`
        );

        text(
            "heroTemp",
            s.temperature_c === null
                ? "—"
                : `${s.temperature_c}°C`
        );

        text(
            "heroCpu",
            `${s.cpu_percent}%`
        );

        text(
            "heroRam",
            `${s.ram_used_gb} / ${s.ram_total_gb} GB`
        );


        // Network
        text(
            "cardNetworkValue",
            n.ssid
        );

        text(
            "cardNetworkSub",
            `${n.ipv4}${
                n.signal_dbm !== null
                    ? ` · ${n.signal_dbm} dBm`
                    : ""
            }`
        );

        text(
            "cardNetworkStatus",
            n.connected
                ? "Connected"
                : "Disconnected"
        );

        dot(
            "cardNetworkDot",
            n.connected
                ? "green"
                : "gray"
        );


        // Bluetooth
        text(
            "cardBtValue",
            bt.connected_count
                ? `${bt.connected_count} connected`
                : `${bt.paired_count} paired`
        );

        text(
            "cardBtSub",
            bt.connected_names.length
                ? bt.connected_names.join(" · ")
                : (
                    bt.paired_names.length
                        ? bt.paired_names.join(" · ")
                        : "No paired devices"
                )
        );

        text(
            "cardBtStatus",
            bt.powered
                ? "On"
                : "Off"
        );

        dot(
            "cardBtDot",
            bt.powered
                ? "green"
                : "gray"
        );


        // Display
        text(
            "cardDisplayValue",
            dp.resolution
        );

        text(
            "cardDisplaySub",
            dp.found
                ? dp.name
                : "No GPIO display detected"
        );

        text(
            "cardDisplayStatus",
            dp.active
                ? "Active"
                : "Stopped"
        );

        dot(
            "cardDisplayDot",
            dp.active
                ? "green"
                : "gray"
        );


        // SSH
        text(
            "cardSshValue",
            sv.ssh
                ? "Enabled"
                : "Disabled"
        );

        text(
            "cardSshSub",
            n.ipv4 !== "No IP"
                ? `nyx@${n.ipv4}`
                : "No network address"
        );

        text(
            "cardSshStatus",
            sv.ssh
                ? "Ready"
                : "Off"
        );

        dot(
            "cardSshDot",
            sv.ssh
                ? "green"
                : "gray"
        );


        // Recovery
        text(
            "cardRecoveryValue",
            r.active
                ? "Active"
                : "Ready"
        );

        text(
            "cardRecoverySub",
            `${r.ssid} · ${r.ip}`
        );

        text(
            "cardRecoveryStatus",
            r.active
                ? "Recovery active"
                : (
                    r.ready
                        ? "Standby"
                        : "Stopped"
                )
        );

        dot(
            "cardRecoveryDot",
            r.active
                ? "orange"
                : (
                    r.ready
                        ? "green"
                        : "gray"
                )
        );


        // Storage
        text(
            "cardStorageValue",
            `${s.disk_used_gb} / ${s.disk_total_gb} GB`
        );

        text(
            "cardStorageSub",
            `${s.disk_percent}% used`
        );

        text(
            "cardStorageStatus",
            s.disk_percent >= 85
                ? "Low space"
                : "Healthy"
        );

        dot(
            "cardStorageDot",
            s.disk_percent >= 85
                ? "orange"
                : "green"
        );


        // System
        text(
            "cardSystemValue",
            s.name
        );

        text(
            "cardSystemSub",
            `Kernel ${s.kernel}`
        );


        // Manager
        text(
            "cardManagerValue",
            sv.manager
                ? "Running"
                : "Stopped"
        );

        text(
            "cardManagerSub",
            window.location.origin
        );

        text(
            "cardManagerStatus",
            sv.manager
                ? "Online"
                : "Stopped"
        );

        dot(
            "cardManagerDot",
            sv.manager
                ? "green"
                : "gray"
        );

    }

    catch(error) {

        console.error(
            "Overview:",
            error
        );
    }
}


/* ==========================================================
   NETWORK
   ========================================================== */

async function loadNetworkPage() {

    try {

        const n =
            await fetchJson(
                "/api/network/status"
            );


        text(
            "networkWifiSub",
            n.connected
                ? `Connected to ${n.ssid}`
                : "Not connected"
        );


        const sw =
            byId("networkWifiSwitch");

        if (sw) {
            sw.classList.toggle(
                "on",
                n.connected
            );
        }


        text(
            "networkSsid",
            n.ssid
        );

        text(
            "networkStatusText",
            n.connected
                ? "Connected"
                : "Idle"
        );

        const statusText =
            byId("networkStatusText");

        const statusDot =
            byId("networkStatusDot");

        if (statusText) {
            statusText.classList.toggle(
                "neutral",
                !n.connected
            );
        }

        if (statusDot) {
            statusDot.style.background =
                n.connected
                    ? "#30D158"
                    : "#C7C7CC";
        }


        text(
            "networkIp",
            n.ipv4
        );

        text(
            "networkGateway",
            n.gateway
        );

        text(
            "networkDns",
            n.dns
        );

        text(
            "networkSignal",
            n.signal_dbm === null
                ? "—"
                : `${n.signal_dbm} dBm`
        );

        text(
            "networkBitrate",
            n.bitrate
        );

        text(
            "networkChannel",
            n.channel
                ? `${n.channel} · ${n.frequency_mhz} MHz`
                : (
                    n.frequency_mhz
                        ? `${n.frequency_mhz} MHz`
                        : "—"
                )
        );

        text(
            "networkInterface",
            n.interface
        );

        text(
            "networkMac",
            n.mac
        );

    }

    catch(error) {

        console.error(
            "Network:",
            error
        );
    }
}


const WIFI_ICON = `
<svg
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.8"
    stroke-linecap="round"
    stroke-linejoin="round"
>
    <path d="M2 8.5a16 16 0 0 1 20 0"/>
    <path d="M5.5 12.5a11 11 0 0 1 13 0"/>
    <path d="M9 16.5a6 6 0 0 1 6 0"/>
    <circle cx="12" cy="19.5" r="1" fill="currentColor" stroke="none"/>
</svg>
`;


async function scanNetworks() {

    const button =
        byId("networkRescan");

    const list =
        byId("networkList");


    if (button) {
        button.disabled = true;
        button.textContent = "Scanning…";
    }


    if (list) {
        list.innerHTML = `
            <div class="placeholder">
                <div class="placeholder-title">
                    Scanning…
                </div>
                <div class="placeholder-text">
                    Reading nearby networks directly from wlan0.
                </div>
            </div>
        `;
    }


    try {

        const data =
            await fetchJson(
                "/api/network/scan",
                {
                    method: "POST"
                }
            );


        if (!data.ok) {
            throw new Error(
                data.error
                || "Wi-Fi scan failed"
            );
        }


        renderNetworks(
            data.networks || []
        );

    }

    catch(error) {

        if (list) {
            list.innerHTML = `
                <div class="placeholder">
                    <div class="placeholder-title">
                        Scan failed
                    </div>
                    <div class="placeholder-text">
                        ${escapeHtml(error.message)}
                    </div>
                </div>
            `;
        }

    }

    finally {

        if (button) {
            button.disabled = false;
            button.textContent = "Rescan";
        }
    }
}


function renderNetworks(networks) {

    const list =
        byId("networkList");

    if (!list) {
        return;
    }


    if (!networks.length) {

        list.innerHTML = `
            <div class="placeholder">
                <div class="placeholder-title">
                    No networks found
                </div>
            </div>
        `;

        return;
    }


    list.innerHTML =
        networks.map(
            network => {

                const security =
                    network.security
                    || "Open";

                const state =
                    network.connected
                        ? `Connected · ${security}`
                        : security;

                const action =
                    network.connected
                        ? ""
                        : `onclick="openWifiModal(
                            '${encodeURIComponent(network.ssid)}',
                            '${encodeURIComponent(security)}'
                           )"`;


                return `
                    <div
                        class="wifi-row ${
                            network.connected
                                ? ""
                                : "clickable"
                        }"
                        ${action}
                    >

                        <div class="wifi-left">

                            <div class="wifi-icon">
                                ${WIFI_ICON}
                            </div>

                            <div>
                                <div class="wifi-name">
                                    ${escapeHtml(network.ssid)}
                                </div>

                                <div class="wifi-state">
                                    ${escapeHtml(state)}
                                </div>
                            </div>

                        </div>


                        <div class="wifi-right">

                            <span class="lock-tag">
                                ${network.signal_percent ?? 0}%
                            </span>

                            ${
                                network.connected
                                    ? '<span class="check">✓</span>'
                                    : '<span class="card-chevron">›</span>'
                            }

                        </div>

                    </div>
                `;
            }
        ).join("");
}


/* ==========================================================
   WI-FI CONNECT
   ========================================================== */

function openWifiModal(
    encodedName,
    encodedSecurity
) {

    const ssid =
        decodeURIComponent(
            encodedName
        );

    const security =
        decodeURIComponent(
            encodedSecurity
        );


    selectedWifi = {
        ssid,
        security,
    };


    text(
        "wifiModalName",
        ssid
    );


    const input =
        byId("wifiPassword");

    if (input) {

        input.value = "";

        input.disabled =
            security === "Open";

        input.placeholder =
            security === "Open"
                ? "No password required"
                : "Wi-Fi password";
    }


    byId("wifiModal")
        ?.classList.add("open");


    if (
        input
        && !input.disabled
    ) {
        setTimeout(
            () => input.focus(),
            100
        );
    }
}


function closeWifiModal() {

    byId("wifiModal")
        ?.classList.remove("open");

    selectedWifi = null;
}


async function connectSelectedWifi() {

    if (!selectedWifi) {
        return;
    }


    const input =
        byId("wifiPassword");


    const password =
        input?.disabled
            ? ""
            : (
                input?.value
                || ""
            );


    const target =
        selectedWifi.ssid;


    closeWifiModal();


    try {

        const data =
            await fetchJson(
                "/api/network/connect",
                {
                    method: "POST",

                    headers: {
                        "Content-Type":
                            "application/json"
                    },

                    body:
                        JSON.stringify({
                            ssid: target,
                            password,
                        })
                }
            );


        if (!data.ok) {

            alert(
                data.error
                || data.output
                || "Could not connect to Wi-Fi."
            );

            return;
        }


        setTimeout(
            () => {
                loadNetworkPage();
                loadOverview();
            },
            1800
        );

    }

    catch(error) {

        /*
         * The browser may lose the old Wi-Fi connection
         * before receiving the response. That does not
         * necessarily mean the switch failed.
         */

        console.log(
            "Wi-Fi switch:",
            error
        );
    }
}


/* ==========================================================
   SYSTEM
   ========================================================== */

async function loadSystemPage() {

    try {

        const data =
            nyxOverview
            || await fetchJson(
                "/api/overview"
            );


        const d = data.device;
        const s = data.system;
        const sv = data.services;


        text("sysModel", d.model);
        text("sysHostname", d.display_name);
        text("sysUptime", d.uptime);

        text(
            "sysOs",
            s.name
        );

        text(
            "sysKernel",
            s.kernel
        );

        text(
            "sysTemp",
            s.temperature_c === null
                ? "—"
                : `${s.temperature_c}°C`
        );

        text(
            "sysCpu",
            `${s.cpu_percent}%`
        );

        text(
            "sysRam",
            `${s.ram_used_gb} / ${s.ram_total_gb} GB · ${s.ram_percent}%`
        );

        text(
            "sysStorage",
            `${s.disk_used_gb} / ${s.disk_total_gb} GB · ${s.disk_percent}%`
        );

        text(
            "sysLoad",
            s.load
        );

        text(
            "sysManager",
            sv.manager
                ? "Running"
                : "Stopped"
        );

        text(
            "sysSsh",
            sv.ssh
                ? "Enabled"
                : "Disabled"
        );

        text(
            "sysRecovery",
            sv.recovery
                ? "Running"
                : "Stopped"
        );

        text(
            "sysDisplay",
            sv.display
                ? "Running"
                : "Stopped"
        );

    }

    catch(error) {

        console.error(
            "System:",
            error
        );
    }
}


/* ==========================================================
   INIT
   ========================================================== */

document.addEventListener(
    "DOMContentLoaded",
    () => {

        document
            .querySelectorAll(
                ".nav-item[data-page]"
            )
            .forEach(
                item => {

                    item.addEventListener(
                        "click",
                        () => {
                            showPage(
                                item.dataset.page
                            );
                        }
                    );
                }
            );


        document
            .querySelectorAll(
                "[data-target]"
            )
            .forEach(
                card => {

                    card.addEventListener(
                        "click",
                        () => {
                            showPage(
                                card.dataset.target
                            );
                        }
                    );
                }
            );


        const requested =
            window.location.hash
                .replace("#", "")
                .trim();


        const allowed = [
            "overview",
            "network",
            "bluetooth",
            "terminal",
            "display",
            "system",
        ];


        showPage(
            allowed.includes(requested)
                ? requested
                : "overview"
        );


        /*
         * Only refresh summary data automatically.
         * Bluetooth discovery is deliberately NOT
         * auto-refreshed because scan results must
         * remain stable while pairing.
         */

        setInterval(
            () => {

                if (
                    byId("page-overview")
                    ?.classList.contains("active")
                ) {
                    loadOverview();
                }

                else if (
                    byId("page-network")
                    ?.classList.contains("active")
                ) {
                    loadNetworkPage();
                }

                else if (
                    byId("page-system")
                    ?.classList.contains("active")
                ) {
                    loadSystemPage();
                }

            },
            5000
        );
    }
);


/* DASHBOARD STATUS CLUSTER V6 START */


function nyxCardByTitle(title) {

    return Array.from(
        document.querySelectorAll(
            "#page-overview .summary-card"
        )
    ).find(
        card =>
            card.querySelector(
                ".card-title"
            )?.textContent.trim() === title
    );
}


function nyxRead(id, fallback = "—") {

    const node =
        document.getElementById(id);

    const value =
        node?.textContent?.trim();

    return value || fallback;
}


function nyxDotTone(id) {

    const node =
        document.getElementById(id);

    if (!node) {
        return "";
    }

    if (
        node.classList.contains(
            "dot-green"
        )
    ) {
        return "green";
    }

    if (
        node.classList.contains(
            "dot-orange"
        )
    ) {
        return "orange";
    }

    return "";
}


function createDashboardStatusCluster() {

    const grid =
        document.querySelector(
            "#page-overview .cards-grid"
        );

    if (
        !grid
        || document.getElementById(
            "dashboardStatusCluster"
        )
    ) {
        return;
    }


    /*
     * Only cards with a true dedicated page
     * remain as normal clickable cards.
     */

    const clickable = [
        "Network",
        "Bluetooth",
        "Terminal",
        "Display",
        "System",
    ];


    const secondary = [
        "SSH",
        "Recovery",
        "Storage",
        "Manager",
    ];


    clickable.forEach(
        title => {

            const card =
                nyxCardByTitle(title);

            if (!card) {
                return;
            }

            card.classList.add(
                "dashboard-clickable"
            );


            if (title === "System") {
                card.classList.add(
                    "dashboard-system-card"
                );
            }
        }
    );


    secondary.forEach(
        title => {

            const card =
                nyxCardByTitle(title);

            card?.classList.add(
                "dashboard-secondary-hidden"
            );
        }
    );


    const cluster =
        document.createElement(
            "div"
        );

    cluster.id =
        "dashboardStatusCluster";

    cluster.className =
        "dashboard-status-card";


    cluster.innerHTML = `
        <div class="dashboard-status-header">

            <div class="dashboard-status-title">
                System status
            </div>

            <div class="dashboard-status-caption">
                Services & device health
            </div>

        </div>


        <div class="dashboard-status-grid">

            <!-- SSH -->

            <div class="dashboard-status-item status-ssh">

                <div class="dashboard-status-top">

                    <div class="dashboard-status-icon">

                        <svg
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.8"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        >
                            <rect
                                x="4"
                                y="5"
                                width="16"
                                height="14"
                                rx="3"
                            />

                            <path d="M8 10l3 2-3 2"/>
                            <path d="M13 15h3"/>

                        </svg>

                    </div>

                    <div class="dashboard-status-label">
                        SSH
                    </div>

                </div>


                <div
                    class="dashboard-status-value"
                    id="clusterSshValue"
                >
                    —
                </div>

                <div
                    class="dashboard-status-sub"
                    id="clusterSshSub"
                >
                    —
                </div>

                <div class="dashboard-status-state">

                    <span
                        class="dashboard-status-dot"
                        id="clusterSshDot"
                    ></span>

                    <span id="clusterSshState">
                        —
                    </span>

                </div>

            </div>


            <!-- Recovery -->

            <div class="dashboard-status-item status-recovery">

                <div class="dashboard-status-top">

                    <div class="dashboard-status-icon">

                        <svg
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.8"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        >
                            <path d="M12 3v4"/>
                            <path d="M5.6 5.6l2.8 2.8"/>
                            <path d="M3 12h4"/>
                            <path d="M5.6 18.4l2.8-2.8"/>
                            <path d="M12 21v-4"/>
                            <path d="M18.4 18.4l-2.8-2.8"/>
                            <path d="M21 12h-4"/>
                            <path d="M18.4 5.6l-2.8 2.8"/>

                        </svg>

                    </div>

                    <div class="dashboard-status-label">
                        Recovery
                    </div>

                </div>


                <div
                    class="dashboard-status-value"
                    id="clusterRecoveryValue"
                >
                    —
                </div>

                <div
                    class="dashboard-status-sub"
                    id="clusterRecoverySub"
                >
                    —
                </div>

                <div class="dashboard-status-state">

                    <span
                        class="dashboard-status-dot"
                        id="clusterRecoveryDot"
                    ></span>

                    <span id="clusterRecoveryState">
                        —
                    </span>

                </div>

            </div>


            <!-- Storage -->

            <div class="dashboard-status-item status-storage">

                <div class="dashboard-status-top">

                    <div class="dashboard-status-icon">

                        <svg
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.8"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        >
                            <ellipse
                                cx="12"
                                cy="6"
                                rx="7"
                                ry="3"
                            />

                            <path d="M5 6v6c0 1.7 3.1 3 7 3s7-1.3 7-3V6"/>

                            <path d="M5 12v6c0 1.7 3.1 3 7 3s7-1.3 7-3v-6"/>

                        </svg>

                    </div>

                    <div class="dashboard-status-label">
                        Storage
                    </div>

                </div>


                <div
                    class="dashboard-status-value"
                    id="clusterStorageValue"
                >
                    —
                </div>

                <div
                    class="dashboard-status-sub"
                    id="clusterStorageSub"
                >
                    —
                </div>

                <div class="dashboard-status-state">

                    <span
                        class="dashboard-status-dot"
                        id="clusterStorageDot"
                    ></span>

                    <span id="clusterStorageState">
                        —
                    </span>

                </div>

            </div>


            <!-- Manager -->

            <div class="dashboard-status-item status-manager">

                <div class="dashboard-status-top">

                    <div class="dashboard-status-icon">

                        <svg
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.8"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        >
                            <rect
                                x="4"
                                y="4"
                                width="16"
                                height="16"
                                rx="3"
                            />

                            <path d="M8 9h8"/>
                            <path d="M8 13h5"/>
                            <path d="M8 17h3"/>

                        </svg>

                    </div>

                    <div class="dashboard-status-label">
                        Manager
                    </div>

                </div>


                <div
                    class="dashboard-status-value"
                    id="clusterManagerValue"
                >
                    —
                </div>

                <div
                    class="dashboard-status-sub"
                    id="clusterManagerSub"
                >
                    —
                </div>

                <div class="dashboard-status-state">

                    <span
                        class="dashboard-status-dot"
                        id="clusterManagerDot"
                    ></span>

                    <span id="clusterManagerState">
                        —
                    </span>

                </div>

            </div>

        </div>
    `;


    grid.appendChild(
        cluster
    );


    syncDashboardStatusCluster();


    /*
     * Existing dashboard.js continues updating the
     * hidden original cards from /api/overview.
     *
     * Observe those updates and mirror them into
     * the shared status card.
     *
     * This avoids touching the working API.
     */

    const observer =
        new MutationObserver(
            () => {
                syncDashboardStatusCluster();
            }
        );


    [
        "cardSshValue",
        "cardSshSub",
        "cardSshStatus",

        "cardRecoveryValue",
        "cardRecoverySub",
        "cardRecoveryStatus",

        "cardStorageValue",
        "cardStorageSub",
        "cardStorageStatus",

        "cardManagerValue",
        "cardManagerSub",
        "cardManagerStatus",
    ].forEach(
        id => {

            const node =
                document.getElementById(
                    id
                );

            if (node) {
                observer.observe(
                    node,
                    {
                        childList: true,
                        characterData: true,
                        subtree: true,
                    }
                );
            }
        }
    );
}


function syncDashboardStatusCluster() {

    if (
        !document.getElementById(
            "dashboardStatusCluster"
        )
    ) {
        return;
    }


    const copy = (
        valueId,
        subId,
        stateId,
        sourceValue,
        sourceSub,
        sourceState,
        sourceDot
    ) => {

        const value =
            document.getElementById(
                valueId
            );

        const sub =
            document.getElementById(
                subId
            );

        const state =
            document.getElementById(
                stateId
            );


        if (value) {
            value.textContent =
                nyxRead(
                    sourceValue
                );
        }

        if (sub) {
            sub.textContent =
                nyxRead(
                    sourceSub
                );
        }

        if (state) {
            state.textContent =
                nyxRead(
                    sourceState
                );
        }


        const dot =
            document.getElementById(
                stateId.replace(
                    "State",
                    "Dot"
                )
            );


        if (dot) {

            dot.className =
                "dashboard-status-dot";


            const tone =
                nyxDotTone(
                    sourceDot
                );


            if (tone) {
                dot.classList.add(
                    tone
                );
            }
        }
    };


    copy(
        "clusterSshValue",
        "clusterSshSub",
        "clusterSshState",
        "cardSshValue",
        "cardSshSub",
        "cardSshStatus",
        "cardSshDot"
    );


    copy(
        "clusterRecoveryValue",
        "clusterRecoverySub",
        "clusterRecoveryState",
        "cardRecoveryValue",
        "cardRecoverySub",
        "cardRecoveryStatus",
        "cardRecoveryDot"
    );


    copy(
        "clusterStorageValue",
        "clusterStorageSub",
        "clusterStorageState",
        "cardStorageValue",
        "cardStorageSub",
        "cardStorageStatus",
        "cardStorageDot"
    );


    copy(
        "clusterManagerValue",
        "clusterManagerSub",
        "clusterManagerState",
        "cardManagerValue",
        "cardManagerSub",
        "cardManagerStatus",
        "cardManagerDot"
    );
}


document.addEventListener(
    "DOMContentLoaded",
    () => {

        setTimeout(
            createDashboardStatusCluster,
            50
        );
    }
);


/* DASHBOARD STATUS CLUSTER V6 END */
