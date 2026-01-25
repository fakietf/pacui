/*
                        _ 
 _ __   __ _  ___ _   _(_)
| '_ \ / _` |/ __| | | | |
| |_) | (_| | (__| |_| | |
| .__/ \__,_|\___|\__,_|_|
|_|                       
*/

use std::io;

fn stdin() -> String {
    let mut res = String::new();

    io::stdin().read_line(&mut res).expect("wuh oh");

    res
}

fn install() {
    println!("> Alright, let's install some packages!\n> Which package(s) do you wish to install? (if there are multiple, separate them with a space)")

}

fn main() {
    println!("> Welcome to pacui! How can I help you?");
    println!("\t > 1. Install a new package (default)\n\t > 2. Uninstall a package\n\t > 3. Upgrade the system");
    println!("Please write your selection:");
    
    let mut selection = match stdin().trim().parse() {
        Ok(n) => n,
        Err(_) => 1
    };

    if selection > 3 {
        selection = 1;
    }

    println!("{selection}");
}
