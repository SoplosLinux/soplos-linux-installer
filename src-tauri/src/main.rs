// Entry point. The same binary has two modes:
//   soplos-linux-installer           the window, run as the live user
//   soplos-linux-installer --helper  the installation itself, run as root
//                                    through `sudo -n` (DESIGN.md, section 2)

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--helper") {
        std::process::exit(soplos_linux_installer_lib::helper::run());
    }

    // WebKitGTK's DMA-BUF renderer can leave the window blank on virtual GPUs, and
    // turning it off makes WebKitGTK 2.54 draw only the parts that change, so the
    // window shows in pieces. The renderer stays on and uses shared memory instead
    // of the GPU, unless the environment already says otherwise.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
        && std::env::var_os("WEBKIT_DMABUF_RENDERER_FORCE_SHM").is_none()
    {
        std::env::set_var("WEBKIT_DMABUF_RENDERER_FORCE_SHM", "1");
    }

    soplos_linux_installer_lib::run();
}
