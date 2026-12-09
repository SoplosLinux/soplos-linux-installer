// Entry point. The same binary has two modes:
//   soplos-linux-installer           the window, run as the live user
//   soplos-linux-installer --helper  the installation itself, run as root
//                                    through `sudo -n` (DESIGN.md, section 2)

/// True when the machine is a virtual machine (VMware, VirtualBox, QEMU/KVM), read
/// from the DMI data before the webview starts.
fn running_in_vm() -> bool {
    const MARKERS: [&str; 6] = ["vmware", "virtualbox", "innotek", "qemu", "kvm", "bochs"];
    ["/sys/class/dmi/id/sys_vendor", "/sys/class/dmi/id/product_name", "/sys/class/dmi/id/board_vendor"]
        .iter()
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .any(|value| {
            let value = value.to_lowercase();
            MARKERS.iter().any(|marker| value.contains(marker))
        })
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--helper") {
        std::process::exit(soplos_linux_installer_lib::helper::run());
    }

    // WebKitGTK's DMA-BUF renderer can leave the window blank on virtual GPUs, and
    // turning it off makes WebKitGTK 2.54 draw only the parts that change, so the
    // window shows in pieces. In a virtual machine the renderer stays on and uses
    // shared memory instead of the GPU. On real hardware nothing is set: WebKitGTK
    // uses its own renderer, and forcing shared memory there left images black.
    if running_in_vm()
        && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
        && std::env::var_os("WEBKIT_DMABUF_RENDERER_FORCE_SHM").is_none()
    {
        std::env::set_var("WEBKIT_DMABUF_RENDERER_FORCE_SHM", "1");
    }

    soplos_linux_installer_lib::run();
}
