use tiny_http::{Header, Response, Server};
const INDEX: &str = include_str!("../index.html");
const CSS: &str = include_str!("../output.css");

use serde::Deserialize;
use directories::ProjectDirs;
use minijinja::{Environment, context};

#[derive(Deserialize)]
struct Config {
    general: General,
    appearence: Appearence,
    search: Search,
    bookmarks: Bookmarks,
    weather: Weather,
    date: Date,
}
#[derive(Deserialize)]
struct General {
    page_name: String,
}
#[derive(Deserialize)]
struct Appearence {
    background_color: String,
    primary_color: String,
    secondary_color: String,
    accent_color: String,
    text_color: String,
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

fn build_html(config: Config) -> Option<String> {
    let mut env = Environment::new();
    if let Ok(_) = env.add_template("index.html", INDEX) {
        if let Ok(t) = env.get_template("index.html") {
            if let Ok(s) = t.render(context!(
                text_color => config.appearence.text_color.as_str(),
                page_name => config.general.page_name.as_str(),
                accent => config.appearence.accent_color.as_str(),
                secondary => config.appearence.secondary_color.as_str(),
                background => config.appearence.background_color.as_str(),
                primary => config.appearence.primary_color.as_str(),
            )) { Some(s) } else { None }
        } else { None }
    } else { None }
}

fn main() {
    let config = read_config();
    if !config.is_none() {
        let html = build_html(config.unwrap());
        if !html.is_none() {
            // bit of serving stuff
            let server = Server::http("127.0.0.1:8000").map_err(std::io::Error::other).expect("Error: Failed to start server.");
            for request in server.incoming_requests() {
                match request.url() {
                    "/" => request.respond(Response::from_string(html.clone().unwrap())
                        .with_header(Header::from_bytes(
                                     "Content-Type",
                         "text/html; charset=utf-8",
                        ).unwrap())).unwrap(),
                    "/output.css" => request.respond(Response::from_string(CSS)
                        .with_header(Header::from_bytes(
                                     "Content-Type",
                         "text/css; charset=utf-8",
                        ).unwrap())).unwrap(),
                    _ => request.respond(Response::from_string("Not Found").with_status_code(404)).unwrap(),
                } 
            }
        } else {
            println!("Error: Failed to build html. Check that homepage.toml exists and is properly formated.");

        }
    } else {
        println!("Error: Failed to read config. Check that homepage.toml exists and is properly formated.");
    }
}
