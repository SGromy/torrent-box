#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let result = torrent_box::dlna::discover().await?;
    println!("Lecteurs compatibles détectés : {}", result.devices.len());
    for device in result.devices {
        println!("{} ({})", device.name, device.ip);
    }
    for warning in result.warnings {
        println!("Remarque : {warning}");
    }
    Ok(())
}
