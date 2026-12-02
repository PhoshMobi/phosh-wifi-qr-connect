# Phosh Wi-Fi QR Connect

Create Wi-Fi networks from WIFI: "uris". This can be used by e.g. camera
applications that scanned a QR code. See
<https://linkutm.com/glossary/wifi-qr-code> for details.

## Build

```sh
cargo build 
meson setup _build 
```

## Install

Install via

```sh
meson install -C _build
```

## Use

*phosh-wifi-qr-connect* should now be the default handler for this URI:

```sh
$ xdg-mime query default x-scheme-handler/wifi
mobi.phosh.WifiQrConnect.desktop
$ gio mime x-scheme-handler/wifi 
Default application for “x-scheme-handler/wifi”: mobi.phosh.WifiQrConnect.desktop
Registered applications:
	mobi.phosh.WifiQrConnect.desktop
Recommended applications:
	mobi.phosh.WifiQrConnect.desktop
```

Test with:

```sh
gio open 'WIFI:T:WPA;S:MyNetwork;P:secret;;'
```

