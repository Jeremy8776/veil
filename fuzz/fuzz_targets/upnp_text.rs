//! What a router on the local network answers to UPnP discovery and SOAP calls: every parser
//! takes any text without a panic.
#![no_main]

use libfuzzer_sys::fuzz_target;
use veil_portmap::upnp::text::{RouterUrl, element, error_code, ssdp_location, wan_service};

fuzz_target!(|text: &str| {
    if let Some(location) = ssdp_location(text) {
        if let Some(url) = RouterUrl::parse(location) {
            let _ = url.join(text);
        }
    }
    let _ = RouterUrl::parse(text);
    let _ = wan_service(text);
    let _ = error_code(text);
    let _ = element(text, "NewExternalIPAddress");
});
