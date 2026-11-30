//! The Flipper's ports by the names printed on its case, which the device tree
//! carries as each connector's `label` (falling back to `"USB-C"` on CardputerZero
//! `dwc2` where `/sys/class/typec` is absent while a UDC is present).

use std::path::PathBuf;

const TYPEC: &str = "/sys/class/typec";
const UDC: &str = "/sys/class/udc";

/// The case's name for the USB-C port a PC plugs into, such as `"USB-C1"` or `"USB-C"`.
pub fn device_port_name() -> String {
    if let Ok(dir) = std::fs::read_dir(TYPEC) {
        let mut ports: Vec<PathBuf> = dir
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().chars().all(|c| c.is_ascii_alphanumeric()))
            })
            .collect();
        ports.sort();
        if let Some(found) = ports
            .into_iter()
            .filter_map(|p| std::fs::read_to_string(p.join("device/of_node/connector/label")).ok())
            .map(|l| l.trim().trim_end_matches('\0').to_string())
            .find(|l| !l.is_empty())
        {
            return found;
        }
    }
    if std::fs::read_dir(UDC).ok().is_some_and(|mut d| d.next().is_some()) {
        return "USB-C".to_string();
    }
    String::new()
}
