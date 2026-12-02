fn main() {
    glib_build_tools::compile_resources(
        &["resources"],
        "resources/mobi.phosh.WifiQrConnect.gresource.xml",
        "mobi.phosh.WifiQrConnect.gresource",
    );
}
