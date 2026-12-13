use std::{error::Error, fs::File, io};

const SPEC_URL: &str =
    "https://raw.githubusercontent.com/discord/discord-api-spec/refs/heads/main/specs/openapi.json";
const OUTPUT_FILE: &str = "discord_openapi_spec.json";

fn main() -> Result<(), Box<dyn Error>> {
    let mut response = reqwest::blocking::get(SPEC_URL)?.error_for_status()?;
    let mut file = File::create(OUTPUT_FILE)?;

    io::copy(&mut response, &mut file)?;

    Ok(())
}
