use clap::{Parser};

#[derive(Parser, Debug)]
#[command(
    name = "jamz",
    about = "Terminal MPRIS display and controller"
)]
pub struct Cli {
    #[arg(short, long, help = "Alternate config file path")]
    pub config: Option<String>,

    #[arg(short, long, help = "Manually enable Discord presence")]
    pub discord_presence: bool,
}
