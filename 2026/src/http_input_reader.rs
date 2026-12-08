use reqwest::cookie::Jar;
use std::fs;
use std::sync::Arc;

pub fn get_input(year: i32, day: i32, separator: &str) -> Vec<String> {
    let token = fs::read_to_string("token").expect("Could not read token file");
    let url = "https://adventofcode.com".parse::<reqwest::Url>().unwrap();
    let cookie_str = format!(
        "session={token}; Domain=.adventofcode.com; Path=/; Expires=Fri, 31 Dec 2027 08:35:37 GMT; Secure; HttpOnly; SameSite=Lax"
    );

    let jar = Arc::new(Jar::default());
    jar.add_cookie_str(&cookie_str, &url);
    let client = reqwest::blocking::Client::builder()
        .cookie_provider(jar)
        .build()
        .expect("Failed to build client");

    let response = client
        .get(format!("https://adventofcode.com/{year}/day/{day}/input"))
        .send()
        .expect("Input request failed")
        .text()
        .unwrap();
    let mut input_vector = Vec::new();
    for s in response.split(separator) {
        if s.is_empty() {
            continue;
        }
        input_vector.push(s.to_owned());
    }
    input_vector
}
