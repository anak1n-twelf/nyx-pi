let selectedSSID = "";


function esc(text) {

    const e =
        document.createElement("div");

    e.textContent =
        String(text ?? "");

    return e.innerHTML;

}


async function loadNetworks() {

    try {

        const r =
            await fetch("/api/wifi");

        const data =
            await r.json();


        let html = "";


        data.networks.forEach(
            network => {

                html += `

                <button
                    class="network"
                    onclick='chooseNetwork(
                        ${JSON.stringify(network.ssid)}
                    )'>

                    <div>

                        <div class="ssid">

                            ${esc(network.ssid)}

                        </div>

                        <div class="meta">

                            ${esc(network.security)}

                        </div>

                    </div>

                    <div class="signal">

                        ${network.signal}%

                    </div>

                </button>

                `;

            }
        );


        document.getElementById(
            "networks"
        ).innerHTML =
            html ||
            '<div class="heading"><p>No saved scan results found.</p></div>';

    }

    catch(error) {

        document.getElementById(
            "networks"
        ).innerHTML =
            '<div class="heading"><p>Unable to load networks.</p></div>';

    }

}


function chooseNetwork(ssid) {

    selectedSSID =
        ssid;

    document.getElementById(
        "dialogSSID"
    ).textContent =
        ssid;

    document.getElementById(
        "ssidInput"
    ).style.display =
        "none";

    document.getElementById(
        "ssidLabel"
    ).style.display =
        "none";

    document.getElementById(
        "passwordInput"
    ).value =
        "";

    document.getElementById(
        "modal"
    ).classList.add(
        "show"
    );

}


function manualNetwork() {

    selectedSSID = "";

    document.getElementById(
        "dialogSSID"
    ).textContent =
        "Other network";

    document.getElementById(
        "ssidLabel"
    ).style.display =
        "block";

    document.getElementById(
        "ssidInput"
    ).style.display =
        "block";

    document.getElementById(
        "modal"
    ).classList.add(
        "show"
    );

}


function closeModal() {

    document.getElementById(
        "modal"
    ).classList.remove(
        "show"
    );

}


async function connectWifi() {

    const manual =
        document.getElementById(
            "ssidInput"
        ).value.trim();

    const ssid =
        selectedSSID || manual;

    const password =
        document.getElementById(
            "passwordInput"
        ).value;

    if (!ssid)
        return;


    const button =
        document.getElementById(
            "connectButton"
        );

    button.disabled = true;


    try {

        const r =
            await fetch(
                "/api/wifi/connect",
                {
                    method:"POST",

                    headers:{
                        "Content-Type":
                            "application/json"
                    },

                    body:JSON.stringify({
                        ssid:ssid,
                        password:password
                    })
                }
            );


        if (!r.ok) {

            const result =
                await r.json();

            alert(
                result.detail ||
                "Unable to start Wi-Fi connection."
            );

            button.disabled = false;

            return;

        }


        closeModal();


        document.getElementById(
            "networkPanel"
        ).style.display =
            "none";


        document.getElementById(
            "connecting"
        ).style.display =
            "block";


        document.getElementById(
            "connectMessage"
        ).innerHTML =
            "Connecting to <b>" +
            esc(ssid) +
            "</b>.<br><br>" +
            "The NYX-SETUP network will disappear.<br>" +
            "Check the Raspberry Pi display for its new IP address.";

    }

    catch(error) {

        closeModal();

        document.getElementById(
            "networkPanel"
        ).style.display =
            "none";

        document.getElementById(
            "connecting"
        ).style.display =
            "block";

    }

}


loadNetworks();
