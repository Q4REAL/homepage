use tiny_http::{Header, Response, Server};
const INDEX: &str = include_str!("../index.html");
use serde::Deserialize;
use directories::ProjectDirs;
use minijinja::{Environment, context};

#[derive(Deserialize)]
struct Config {
    apearence: Apearence,
    search: Search,
    bookmarks: Bookmarks,
    weather: Weather,
    date: Date,
}
#[derive(Deserialize)]
struct Apearence {
    background_color: String,
    accent_color: String,
    font_size: u32,
    background_image: String
}
#[derive(Deserialize)]
struct Search {
    show_searchbar: bool,
    search_engines: Vec<[String; 2]>
}
#[derive(Deserialize)]
struct Bookmarks {
    show_bookmarks: bool,
    bookmarks: Vec<[String; 2]>
}
#[derive(Deserialize)]
struct Weather {
    show_weather: bool
}
#[derive(Deserialize)]
struct Date {
    show_date: bool,
    format: String,
}

fn read_config() -> Option<Config> {
    if let Some(pd) = ProjectDirs::from("dev",  "q4r", "homepage") {
        let d = pd.config_dir();
        if let Ok(t) = std::fs::read_to_string(d.join("homepage.toml")) {
            if let Ok(c) = toml::from_str(&t) { Some(c) } else { None }
        } else {
            None
        }
    } else {
        None
    }
}



fn main() {
    if !read_config().is_none() {
        // bit of serving stuff
        let server = Server::http("127.0.0.1:8000").map_err(std::io::Error::other).expect("Error: Failed to start server.");
        for request in server.incoming_requests() {
            let response = Response::from_string(INDEX)
                .with_header(Header::from_bytes(
                             "Content-Type",
                 "text/html; charset=utf-8",
            ).unwrap());
            request.respond(response).unwrap();
        }
    } else {
        println!("Error: Failed to read config. Check that homepage.toml exists and is properly formated.");
    }
}
