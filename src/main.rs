use tiny_http::{Header, Response, Server};
const INDEX: &str = include_str!("../index.html");
const CSS: &str = include_str!("../output.css");

use serde::{Deserialize, Serialize};
use directories::ProjectDirs;
use minijinja::{Environment, Value, context, value::Serde};

use std::{path::Path, fs::File};

#[derive(Deserialize, Serialize)]
struct Config {
    general: General,
    appearence: Appearence,
    search: Search,
    bookmarks: Bookmarks,
    weather: Weather,
    date: Date,
    hero: Hero,
}
#[derive(Deserialize, Serialize)]
struct General {
    page_name: String,
}
#[derive(Deserialize, Serialize)]
struct Appearence {
    button_border: u32,
    container_border: u32,
    background_color: String,
    primary_color: String,
    secondary_color: String,
    accent_color: String,
    text_color: String,
    font_size: u32,
    background_image: String,
    container_border_style: String,
    button_border_style: String,
}
#[derive(Deserialize, Serialize)]
struct Search {
    show_search: bool,
    search_engines: Vec<[String; 2]>
}
#[derive(Deserialize, Serialize)]
struct Bookmarks {
    show_bookmarks: bool,
    bookmarks: Vec<Bookmark>
}
#[derive(Deserialize, Serialize)]
struct Bookmark {
    name: String,
    url: String,
}
#[derive(Deserialize, Serialize)]
struct Weather {
    show_weather: bool
}
#[derive(Deserialize, Serialize)]
struct Date {
    show_date: bool,
    format: String,
}
#[derive(Deserialize, Serialize)]
struct Hero {
    show_hero_text: bool,
    show_hero_image: bool,
    hero_image: String,
    hero_text: String,
    hero_text_above: bool,
}

// locates the apropriate config folder and loads the TOML it as a struct.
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

fn get_hero_mime(config: &Config) -> String {
    mime_guess::from_path(&config.hero.hero_image)
            .first_or_octet_stream()
            .to_string()
}

// fill in the HTML template using minijinja and the TOML config
fn build_html(config: &Config) -> Option<String> {
    let mut env = Environment::new();
    if let Ok(_) = env.add_template("index.html", INDEX) {
        if let Ok(t) = env.get_template("index.html") {
            let show_search: String = if config.search.show_search {String::from("flex")} else {String::from("hidden")};
            let show_hero_text: String = if config.hero.show_hero_text && !config.hero.hero_text_above {String::from("block")} else {String::from("hidden")};
            let show_bookmarks: String = if config.bookmarks.show_bookmarks {String::from("flex")} else {String::from("hidden")};
            let show_hero_image: String = if config.hero.show_hero_image {String::from("/hero_image")}
                else {String::new()};
            let show_hero_text_above = if config.hero.hero_text_above && config.hero.show_hero_text {String::from("block")} else {String::from("hidden")};
            let hero_margin: String = if config.hero.show_hero_image || config.hero.show_hero_text {String::from("h-6")} else {String::new()};
            let hero_margin_above: String = if config.hero.show_hero_image && config.hero.show_hero_text && config.hero.hero_text_above {String::from("h-6")} else {String::new()};
            if let Ok(s) = t.render(context!(
                text_color => config.appearence.text_color.as_str(),
                show_search => show_search,
                show_bookmarks => show_bookmarks,
                page_name => config.general.page_name.as_str(),
                accent => config.appearence.accent_color.as_str(),
                secondary => config.appearence.secondary_color.as_str(),
                background => config.appearence.background_color.as_str(),
                primary => config.appearence.primary_color.as_str(),
                bookmarks => Value::from(Serde(&config.bookmarks.bookmarks)),
                button_border => config.appearence.button_border,
                container_border => config.appearence.container_border,
                container_border_style => config.appearence.container_border_style.as_str(),
                button_border_style => config.appearence.button_border_style.as_str(),
                hero_image => show_hero_image,
                hero_margin => hero_margin,
                show_hero_text => show_hero_text,
                hero_text => config.hero.hero_text.as_str(),
                show_hero_text_above => show_hero_text_above,
                hero_margin_above => hero_margin_above,
            )) { Some(s) } else { None }
        } else { None }
    } else { None }
}

fn main() {
    let config = read_config();
    if !config.is_none() {
        let html = build_html(config.as_ref().unwrap());
        if !html.is_none() {
            // bit of serving stuff
            let server = Server::http("127.0.0.1:8000").map_err(std::io::Error::other).expect("Error: Failed to start server.");
            for request in server.incoming_requests() {
                // routes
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
                    "/hero_image" => request.respond(Response::from_file(File::open(&Path::new(&config.as_ref().unwrap().hero.hero_image)).expect("Error: Failed to read hero_image"))
                        .with_header(Header::from_bytes(
                                     "Content-Type",
                         get_hero_mime(config.as_ref().unwrap()),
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
