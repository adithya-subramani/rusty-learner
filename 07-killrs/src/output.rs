pub fn message(funny: &str, professional: &str) {
    let humor = match crate::config::load_config() {
        Ok(c) => c.output.humor,
        Err(e) => {
            eprintln!("Something went wrong: {}", e);
            return;
        }
    };
    if humor {
        println!("{}", funny);
    } else {
        println!("{}", professional);
    }
}

pub fn err_message(funny: &str, professional: &str) {
    let humor = match crate::config::load_config() {
        Ok(c) => c.output.humor,
        Err(e) => {
            eprintln!("Something went wrong: {}", e);
            return;
        }
    };
    if humor {
        eprintln!("{}", funny);
    } else {
        eprintln!("{}", professional);
    }
}