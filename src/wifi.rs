// SPDX-FileCopyrightText: 2026 Phosh.mobi e.V.
// SPDX-License-Identifier: GPL-3.0-or-later

use gettextrs::gettext;
use log::trace;
use std::collections::HashMap;
use zbus::{Connection, OwnedObjectPath, OwnedVariant, Proxy, Variant};

use crate::util::gettextf;

#[derive(Default, Clone)]
pub struct Wifi {
    pub ssid: String,
    pub password: String,
    pub security: String,
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(n) = chars.next() {
                out.push(n);
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn parse_wifi(qrcode: &str) -> Result<Wifi, String> {
    let payload: String = if let Some(escaped) = qrcode.strip_prefix("wifi:///") {
        urlencoding::decode(escaped)
            .map_err(|_| gettext("Invalid URL encoding"))?
            .to_string()
    } else {
        qrcode
            .strip_prefix("WIFI:")
            .or_else(|| qrcode.strip_prefix("wifi:"))
            .ok_or(gettext("Not a WIFI: QR code"))?
            .to_string()
    };
    let mut fields = HashMap::new();
    let mut current = String::new();
    let mut escaped = false;
    let mut parts = Vec::new();
    for c in payload.chars() {
        if escaped {
            current.push('\\');
            current.push(c);
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == ';' {
            parts.push(std::mem::take(&mut current));
        } else {
            current.push(c);
        }
    }
    if escaped {
        current.push('\\');
    }
    if !current.is_empty() {
        parts.push(current);
    }
    for part in parts {
        trace!("part: {}", part);
        if let Some((k, v)) = part.split_once(':') {
            fields.insert(k.to_string(), unescape(v));
        }
    }
    let ssid = fields
        .remove("S")
        .filter(|s| !s.is_empty())
        .ok_or("Wi-Fi QR code has no SSID")?;
    let security = fields
        .remove("T")
        .unwrap_or_else(|| "nopass".into())
        .to_ascii_lowercase();
    if !["nopass", "wpa", "wpa2", "wpa3", "wpa/wpa2"].contains(&security.as_str()) {
        return Err(gettextf("Unsupported Wi-Fi security: {}", &[&security]));
    }
    let password = fields.remove("P").unwrap_or_default();
    if security != "nopass" && password.is_empty() {
        return Err(gettext("Wi-Fi QR code has no password"));
    }
    Ok(Wifi {
        ssid,
        password,
        security,
    })
}

pub async fn add_and_activate(wifi: &Wifi) -> Result<(), zbus::Error> {
    let conn = Connection::system().await?;
    let proxy = Proxy::new(
        &conn,
        "org.freedesktop.NetworkManager",
        "/org/freedesktop/NetworkManager",
        "org.freedesktop.NetworkManager",
    )
    .await?;
    let mut settings: HashMap<String, HashMap<String, OwnedVariant>> = HashMap::new();
    let mut connection = HashMap::new();
    connection.insert("id".into(), Variant::from(wifi.ssid.clone()).try_into()?);
    connection.insert("type".into(), Variant::from("802-11-wireless").try_into()?);
    connection.insert("autoconnect".into(), Variant::from(false).try_into()?);
    settings.insert("connection".into(), connection);
    let mut wireless = HashMap::new();
    wireless.insert(
        "ssid".into(),
        Variant::from(wifi.ssid.as_bytes().to_vec()).try_into()?,
    );
    wireless.insert(
        "mode".into(),
        Variant::from("infrastructure".to_string()).try_into()?,
    );
    settings.insert("802-11-wireless".into(), wireless);
    if wifi.security != "nopass" {
        let mut sec = HashMap::new();
        sec.insert(
            "key-mgmt".into(),
            Variant::from("wpa-psk".to_string()).try_into()?,
        );
        sec.insert(
            "psk".into(),
            Variant::from(wifi.password.clone()).try_into()?,
        );
        settings.insert("802-11-wireless-security".into(), sec);
    }
    let device: OwnedObjectPath = "/".try_into()?;
    let specific: OwnedObjectPath = "/".try_into()?;
    let options: HashMap<String, OwnedVariant> = HashMap::new();
    let _: (
        OwnedObjectPath,
        OwnedObjectPath,
        HashMap<String, OwnedVariant>,
    ) = proxy
        .call(
            "AddAndActivateConnection2",
            &(settings, device, specific, options),
        )
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::wifi::*;

    #[test]
    fn test_parse_wifi() {
        let parsed = parse_wifi("WIFI:T:WPA;S:MyNetwork;P:secret;;").unwrap();
        assert_eq!(parsed.ssid, "MyNetwork");
        assert_eq!(parsed.password, "secret");
        assert_eq!(parsed.security, "wpa");
    }

    #[test]
    fn test_parse_pseudo_uri() {
        let parsed = parse_wifi("wifi:///T:WPA;S:MyNetwork;P:sec%20ret;;").unwrap();
        assert_eq!(parsed.ssid, "MyNetwork");
        assert_eq!(parsed.password, "sec ret");
        assert_eq!(parsed.security, "wpa");
    }
}
