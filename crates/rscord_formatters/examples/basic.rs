use rscord_formatters::*;
use rscord_snowflake::UserId;

fn main() {
    println!("{}", bold("Welcome!"));
    println!("{}", user_mention(UserId::new(123456789012345678)));
    println!("{}", code_block("fn main() {}", Some("rust")));
    println!(
        "{}",
        time_from_seconds(1_718_000_000, TimestampStyle::RelativeTime)
    );
    println!(
        "{}",
        hyperlink("rscord", "https://github.com/voctal/rscord")
    );
    println!(
        "{}\n{}",
        heading("List title", 2),
        unordered_list(["Something", "Something else", "Something else again"])
    );
}
