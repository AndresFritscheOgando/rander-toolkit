mod utils;

use utils::uuids::generate_custom_uuid;
use colored::Colorize;

fn main() {
    println!("{}", generate_custom_uuid().blue());
}
