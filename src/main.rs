mod view;
use bd_installer::{
    fixture,
    plan::{Draft, Mode, Plan},
};
use std::path::PathBuf;

fn draft(mode: Mode, args: &[String]) -> Result<Draft, String> {
    if args.len() != 4 {
        return Err("Expected DEST TIMEZONE KEYMAP USERNAME".into());
    }
    Ok(Draft {
        mode,
        destination: PathBuf::from(&args[0]),
        timezone: args[1].clone(),
        keymap: args[2].clone(),
        username: args[3].clone(),
    })
}
fn cli(args: &[String]) -> Result<(), String> {
    match args {
        [option] if option == "--help" || option == "-h" => {
            println!(
                "Vesper Linux installer development preview\n  bd-installer [--headless-check]\n  bd-installer --plan full|sibling /tmp/vesper-installer-NAME TIMEZONE KEYMAP USERNAME\n  bd-installer --fixture /tmp/vesper-installer-NAME TIMEZONE KEYMAP USERNAME REVIEWED_SHA256\nNo actual devices, mounting, OS installation, bootloader, login or passwords."
            );
            Ok(())
        }
        [option, mode, rest @ ..] if option == "--plan" => {
            let mode = match mode.as_str() {
                "full" => Mode::FullDisk,
                "sibling" => Mode::Sibling,
                _ => return Err("Mode must be full or sibling".into()),
            };
            let plan = Plan::from_draft(&draft(mode, rest)?)?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &serde_json::json!({"digest":plan.digest()?,"plan":plan})
                )
                .map_err(|e| e.to_string())?
            );
            Ok(())
        }
        [option, rest @ ..] if option == "--fixture" && rest.len() == 5 => {
            let plan = Plan::from_draft(&draft(Mode::FullDisk, &rest[..4])?)?;
            let receipt = fixture::apply(&plan, &rest[4])?;
            println!(
                "{}",
                serde_json::to_string_pretty(&receipt).map_err(|e| e.to_string())?
            );
            Ok(())
        }
        _ => Err("Unknown arguments. Use --help.".into()),
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args == ["--headless-check"] {
        view::run(args == ["--headless-check"]);
    } else if let Err(e) = cli(&args) {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
