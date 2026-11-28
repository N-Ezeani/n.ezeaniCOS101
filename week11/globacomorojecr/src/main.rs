
use std::fs::File;
use std::io::{self, Read};

struct Globacom {
    role: String,
}

fn administrator() {
    let mut file = File::open("globacom_db.sql").unwrap();
    let mut data = String::new();
    file.read_to_string(&mut data).unwrap();

    println!("{}", data);
}

fn project_manager() {
    let mut file = File::open("project_tb.sql").unwrap();
    let mut data = String::new();
    file.read_to_string(&mut data).unwrap();

    println!("{}", data);
}

fn employee() {
    let mut file = File::open("staff_tb.sql").unwrap();
    let mut data = String::new();
    file.read_to_string(&mut data).unwrap();

    println!("{}", data);
}

fn customer() {
    let mut file = File::open("customer_tb.sql").unwrap();
    let mut data = String::new();
    file.read_to_string(&mut data).unwrap();

    println!("{}", data);
}

fn vendor() {
    let mut file = File::open("dataplan_tb.sql").unwrap();
    let mut data = String::new();
    file.read_to_string(&mut data).unwrap();

    println!("{}", data);
}

fn main() {
    println!("WELCOME TO GLOBACOM DATABASE");

    println!("1. Administrator");
    println!("2. Project Manager");
    println!("3. Employee");
    println!("4. Customer");
    println!("5. Vendor");

    println!("Pick your office:");

    let mut choice = String::new();

    io::stdin().read_line(&mut choice).unwrap();

    let user = Globacom {
        role: choice.trim().to_string(),
    };

    match user.role.as_str() {
        "1" => administrator(),
        "2" => project_manager(),
        "3" => employee(),
        "4" => customer(),
        "5" => vendor(),
        _ => println!("wrong input"),
    }
}
