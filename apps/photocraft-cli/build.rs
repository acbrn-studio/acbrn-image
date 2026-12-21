// Modificado por A.CBRN! Creative Studio para A.CBRN! Image. Obra original: PhotoCraft del equipo ArtCraft (https://github.com/storytold/photocraft), Apache-2.0.
//! Windows only: embed the app icon and version info (VERSIONINFO) into `acbrn-image-cli.exe`.
//!
//! On every other target this does nothing, even when `ACBRN_IMAGE_REQUIRE_WINRES` is set. A
//! missing resource compiler is a warning, so a cross-compile from macOS or Linux still links,
//! unless `ACBRN_IMAGE_REQUIRE_WINRES=1` (set by the release packaging script) turns it into a
//! build error.

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/acbrn-image.ico");
    println!("cargo:rerun-if-env-changed=ACBRN_IMAGE_REQUIRE_WINRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    // Printing to PDF (winprint's `PdfCreateRenderer`) imports Windows.Data.Pdf.dll, which
    // stripped Windows images (NTLite, some N/LTSC builds) lack. A load-time import stops the exe
    // from starting at all ("windows.data.pdf.dll was not found", #5884), so load it on first use;
    // the print command checks for it first and reports an error instead.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:windows.data.pdf.dll");
        println!("cargo:rustc-link-arg-bins=delayimp.lib");
    }
    let mut res = winresource::WindowsResource::new();
    // FileVersion / ProductVersion strings and the numeric FILEVERSION / PRODUCTVERSION are left
    // to `WindowsResource::new`, which reads the Cargo package version. A pre-release such as
    // `1.2.3-rc.1` stays in the strings; the numeric fields are `1.2.3.0`.
    res.set_icon("../../assets/app-icon/acbrn-image.ico")
        .set("ProductName", "A.CBRN! Image")
        .set("FileDescription", "A.CBRN! Image command-line interface")
        .set("CompanyName", "A.CBRN! Creative Studio")
        .set("LegalCopyright", "Copyright (c) the PhotoCraft authors; modificaciones Copyright (c) 2026 A.CBRN! Creative Studio. MIT OR Apache-2.0.")
        .set("OriginalFilename", "acbrn-image-cli.exe")
        .set("InternalName", "acbrn-image-cli");
    if let Err(err) = res.compile() {
        if std::env::var_os("ACBRN_IMAGE_REQUIRE_WINRES").is_some() {
            return Err(std::io::Error::other(format!(
                "embedding Windows resources into photocraft-cli.exe failed: {err}. \
                 Install the Windows SDK resource compiler (rc.exe) or mingw-w64 windres and rebuild."
            )));
        }
        println!("cargo:warning=photocraft-cli.exe built without icon/version resources: {err}");
    }
    Ok(())
}
