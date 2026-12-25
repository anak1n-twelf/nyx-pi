#!/usr/bin/env python3
"""Offline checks for the onboarding daemon's decisions. Needs only Python 3:
python3 deployment/onboarding/tests.py"""

import importlib.machinery
import importlib.util
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent


def load():
    loader = importlib.machinery.SourceFileLoader("nyx_onboard", str(HERE / "nyx-onboard"))
    module = importlib.util.module_from_spec(importlib.util.spec_from_loader("nyx_onboard", loader))
    loader.exec_module(module)
    return module


onboard = load()


def network(ssid, signal, freq, security=""):
    return onboard.parse_networks(":".join([ssid.encode().hex(), str(freq), str(signal), security]))[0]


class Networks(unittest.TestCase):
    def test_groups_cells_and_keeps_strongest(self):
        text = "\n".join([
            "416e61:2437:42:WPA2", "416e61:5180:71:WPA2 WPA3", "426f62:2462:20:", "nothex:1:1:Open",
        ])
        found = onboard.parse_networks(text, "Other")
        self.assertEqual([n["ssid"] for n in found], ["Ana", "Bob"])
        ana = found[0]
        self.assertEqual((ana["signal"], ana["security"], len(ana["cells"])), (71, "psk", 2))
        self.assertEqual(ana["cells"], [(42, 2437), (71, 5180)])
        self.assertEqual(network("Ab", 10, 2412)["security"], "open")
        self.assertEqual(network("Ab", 10, 2412, "WPA2 WPA3")["security"], "psk")
        self.assertEqual(network("Ab", 10, 2412, "WPA3")["security"], "sae")
        self.assertEqual(network("Ab", 10, 2412, "802.1X")["security"], "unsupported")
        self.assertEqual(network("Ab", 10, 2412, "WEP")["security"], "unsupported")

    def test_ignores_malformed_and_own_ssid(self):
        good = "Café".encode().hex()
        text = "\n".join(["zz:1:1:x", f"{good}:2412", f"{good}:2412:50:WPA2", f"{good}:2412:10:WPA2", "3:2412:20:WPA2"])
        found = onboard.parse_networks(text)
        self.assertEqual([(n["ssid"], n["signal"]) for n in found], [("Café", 50)])
        self.assertEqual(onboard.parse_networks("", "Café"), [])

    def test_signal_and_cells_are_ints(self):
        cells = "416e61:5220:64:WPA2\n416e61:2412:30:WPA2"
        found = onboard.parse_networks(cells)
        self.assertEqual(found[0]["id"], "416e61")
        self.assertEqual([c[0] for c in found[0]["cells"]], [64, 30])
        self.assertEqual(found[0]["cells"][1], (30, 2412))


class Channels(unittest.TestCase):
    def test_bands(self):
        self.assertEqual(onboard.band_channel(2412), ("bg", 1))
        self.assertEqual(onboard.band_channel(2462), ("bg", 11))
        self.assertEqual(onboard.band_channel(5220), ("a", 44))
        self.assertEqual(onboard.band_channel(5745), ("a", 149))

    def test_allowed_ap_channels(self):
        for freq in (2412, 2462, 5180, 5240, 5745, 5825):
            self.assertTrue(onboard.ap_can_use(freq), freq)
        for freq in (0, 2467, 5260, 5500, 5700, 5835):
            self.assertFalse(onboard.ap_can_use(freq), freq)

    def test_joining_keeps_the_ap_channel_when_possible(self):
        near = {"cells": [(70, 2437), (80, 2462)]}
        self.assertEqual(onboard.join_freq(near, 2437), 2437)
        self.assertEqual(onboard.join_freq(near, 2412), 2462)
        five = {"cells": [(80, 5220), (50, 5500)]}
        self.assertEqual(onboard.join_freq(five, 2437), 5220)
        self.assertIsNone(onboard.join_freq({"cells": [(90, 5500)]}, 2437))
        self.assertEqual(onboard.join_freq({"cells": [(20, 2462)]}, 2437), 2462)


class Passwords(unittest.TestCase):
    def test_wifi_rules(self):
        self.assertTrue(onboard.password_ok("", "open"))
        self.assertTrue(onboard.password_ok("anything at all", "owe"))
        self.assertFalse(onboard.password_ok("short", "psk"))
        self.assertTrue(onboard.password_ok("eightchr", "psk"))
        self.assertTrue(onboard.password_ok("a" * 63, "psk"))
        self.assertTrue(onboard.password_ok("a" * 64, "psk"))
        self.assertFalse(onboard.password_ok("z" * 64, "psk"))
        self.assertFalse(onboard.password_ok("seven77", "sae"))
        self.assertTrue(onboard.password_ok("eightchr", "sae"))
        self.assertTrue(onboard.password_ok("a space ok", "sae"))
        self.assertFalse(onboard.password_ok("bad\npassword", "psk"))
        self.assertFalse(onboard.password_ok("caf\u00e9pass1", "psk"))

    def test_failure_reason(self):
        self.assertEqual(onboard.why("Secrets were required, but not provided"), "password")
        self.assertEqual(onboard.why("802-1x supplicant authentication failed"), "password")
        self.assertEqual(onboard.why("IP configuration could not be reserved"), "address")
        self.assertEqual(onboard.why("DHCP timed out"), "address")
        self.assertEqual(onboard.why("The Wi-Fi network could not be found"), "missing")
        self.assertEqual(onboard.why("something else"), "unknown")


class Profiles(unittest.TestCase):
    def test_escape_and_ssid_bytes(self):
        self.assertEqual(onboard.escape(" a\\b "), "\\sa\\\\b\\s")
        profile = onboard.client_profile("wlan0", "a;b]\u00e9".encode(), "psk", " pass\\word ", freq=5220)
        self.assertIn("ssid=97;59;98;93;195;169;\n", profile)
        self.assertIn("psk=\\spass\\\\word\\s\n", profile)
        self.assertIn("band=a\nchannel=44\n", profile)
        self.assertIn("autoconnect-retries=0\n", profile)
        self.assertNotIn("\n\n\n", profile)

    def test_security_modes(self):
        open_profile = onboard.client_profile("wlan0", b"Cafe", "open", "")
        self.assertNotIn("[wifi-security]", open_profile)
        sae = onboard.client_profile("wlan0", b"Home", "sae", "password1")
        self.assertIn("key-mgmt=sae\n", sae)
        psk = onboard.client_profile("wlan0", b"Home", "psk", "password1")
        self.assertIn("key-mgmt=wpa-psk\n", psk)
        self.assertNotIn("band=", psk)

    def test_ap_is_open_and_has_no_gateway(self):
        profile = onboard.ap_profile("nyxap0", "NYX-SETUP-ABCD", 2437)
        self.assertIn("mode=ap\nband=bg\nchannel=6\n", profile)
        self.assertIn("method=manual\naddress1=10.42.0.1/24\nnever-default=true\n", profile)
        self.assertNotIn("method=shared", profile)
        self.assertNotIn("wifi-security", profile)

    def test_stable_names(self):
        first = onboard.profile_name(b"Home")
        self.assertEqual(first, onboard.profile_name(b"Home"))
        self.assertNotEqual(first, onboard.profile_name(b"Home2"))
        self.assertRegex(first, r"^nyx-wifi-[0-9a-f]{10}$")



def daemon(claimed=False, has_app=True, link=True, reaches=True, opened=None):
    """An Onboard with the machine around it replaced: only its decisions run."""
    with mock.patch.object(onboard, "settings", return_value=("NYX-SETUP-TEST", claimed)):
        d = onboard.Onboard()
    d.has_app, d.opened, d.calls = has_app, opened, []
    d.refresh_claim = lambda: None
    d.open = lambda now: d.calls.append("open")
    d.close = lambda: d.calls.append("close")
    d.try_saved = lambda now: d.calls.append("try")
    d.start_dns = lambda: None
    d.world = {"linked": link, "internet": reaches}
    return d


def tick(d, now):
    with mock.patch.multiple(onboard, keep_radio_on=lambda: None, wifi_iface=lambda: "wlan0",
                             linked=lambda: d.world["linked"], internet=lambda: d.world["internet"],
                             addresses=lambda: [], saved_networks=lambda: [("u", "61")], read=lambda path: "up"):
        d.tick(now)


class WhenTheHotspotOpens(unittest.TestCase):
    def test_first_time_even_with_cable_and_internet(self):
        d = daemon(claimed=False)
        tick(d, 0)
        self.assertEqual(d.calls, ["open"])

    def test_not_when_claimed_and_online(self):
        d = daemon(claimed=True)
        tick(d, 0)
        tick(d, 600)
        self.assertEqual(d.calls, [])

    def test_internet_lost_with_the_router_still_there(self):
        d = daemon(claimed=True, reaches=False)
        tick(d, 0)
        tick(d, onboard.GRACE - 1)
        self.assertEqual(d.calls, [])
        tick(d, onboard.GRACE)
        self.assertEqual(d.calls, ["open"])

    def test_finish_without_internet_is_respected(self):
        d = daemon(claimed=True, reaches=False)
        d.dismissed = True
        tick(d, 0)
        tick(d, 600)
        self.assertEqual(d.calls, [])
        d.world["linked"] = False           # the link going is news again
        tick(d, 700)
        tick(d, 700 + onboard.GRACE)
        self.assertEqual(d.calls, ["open"])

    def test_stays_open_until_there_is_a_password(self):
        d = daemon(claimed=False, opened=1)
        d.ap, d.tried, d.dns = "nyxap0", 0, mock.Mock(poll=lambda: None)
        tick(d, onboard.CLOSE_MAX * 3)
        self.assertEqual(d.calls, [])
        d.claimed = True
        tick(d, onboard.CLOSE_MAX * 4)
        tick(d, onboard.CLOSE_MAX * 5 + 1)
        self.assertEqual(d.calls, ["close"])


class AppPassword(unittest.TestCase):
    def test_open_until_claimed(self):
        d = daemon(claimed=False)
        self.assertTrue(d.allowed(""))
        with mock.patch.object(onboard, "web_app", return_value=(200, {})), \
                mock.patch.object(onboard, "write_settings"):
            status, _, token = d.set_password("a good password")
        self.assertEqual((status, d.claimed), (200, True))
        self.assertTrue(d.allowed(token))
        self.assertFalse(d.allowed(""))
        self.assertEqual(d.status(""), {"phase": "login", "hotspot": "NYX-SETUP-TEST"})
        self.assertIn("networks", d.status(token))

    def test_cannot_be_replaced_from_the_hotspot(self):
        d = daemon(claimed=True)
        with mock.patch.object(onboard, "web_app") as app:
            self.assertEqual(d.set_password("another password")[0], 409)
        app.assert_not_called()

    def test_login(self):
        d = daemon(claimed=True)
        for code, error in ((401, "wrong"), (429, "wait"), (0, "noapp")):
            with mock.patch.object(onboard, "web_app", return_value=(code, {})):
                status, answer, token = d.login("x")
            self.assertEqual((status, answer["error"], token), (code or 502, error, None))
        with mock.patch.object(onboard, "web_app", return_value=(200, {})):
            self.assertTrue(d.allowed(d.login("x")[2]))


if __name__ == "__main__":
    unittest.main()
