let selectedSSID = "";


function esc(text) {

    const e =
        document.createElement("div");

    e.textContent =
        String(text ?? "");

    return e.innerHTML;

}


function networkButton(network) {

    // Names come from any router nearby, so they only ever go in as text.
    const line = (name, text) => {

        const e =
            document.createElement("div");

        e.className = name;
        e.textContent = text;

        return e;

    };

    const button =
        document.createElement("button");

    const names =
        document.createElement("div");

    button.className = "network";

    names.append(
        line("ssid", network.ssid),
        line("meta", network.security)
    );

    button.append(
        names,
        line("signal", `${network.signal}%`)
    );

    button.addEventListener(
        "click",
        () => chooseNetwork(network.ssid)
    );

    return button;

}


function showNotice(text) {

    document.getElementById(
        "networks"
    ).innerHTML =
        `<div class="heading"><p>${esc(text)}</p></div>`;

}


async function loadNetworks() {

    try {

        const r =
            await fetch("/api/wifi");

        const data =
            await r.json();

        if (!data.networks.length) {

            showNotice("No networks found. Use \"Other network\".");

            return;

        }

        document.getElementById(
            "networks"
        ).replaceChildren(
            ...data.networks.map(networkButton)
        );

    }

    catch(error) {

        showNotice("Unable to load networks.");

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
                        password:password,
                        hidden:!selectedSSID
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
            "The NYX-SETUP network will disappear.<br><br>" +
            "If it comes back in a minute, the password was wrong: " +
            "join it again and retry.";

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
