pub fn read_input() -> String {
    let mut buffer: String = String::new();
    std::io::stdin().read_line(&mut buffer).unwrap();
    
    // return the value
    buffer
}

pub fn read_u32() -> u32 {
    loop {
        let input = read_input();
        if let Ok(v) = input.trim().parse::<u32>() {
            return v;
        }
        println!("Please enter a valid number:");
    }
}