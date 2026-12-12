use tiny_http::{Header, Response, Server};
const INDEX: &str = include_str!("../index.html");
const CSS: &str = include_str!("../output.css");

use serde::{Deserialize, Serialize};
use directories::ProjectDirs;
use minijinja::{Environment, Value, context, value::Serde};

use std::{path::Path, fs::File};

#[derive(Deserialize, Serialize, Debug)]
struct Config {
    general: General,
    appearence: Appearence,
    search: Search,
    bookmarks: Bookmarks,
    weather: Weather,
    datetime: DateTime,
    hero: Hero,
}
#[derive(Deserialize, Serialize, Debug)]
struct General {
    page_name: String,
}
#[derive(Deserialize, Serialize, Debug)]
struct Appearence {
    button_border: u32,
    container_border: u32,
    background_color: String,
    primary_color: String,
    secondary_color: String,
    accent_color: String,
    text_color: String,
    font_size: u32,
    show_background_image: bool,
    background_image: String,
    container_border_style: String,
    button_border_style: String,
}
#[derive(Deserialize, Serialize, Debug)]
struct Search {
    show_search: bool,
    search_engines: Vec<SearchEngine>
}
#[derive(Deserialize, Serialize, Debug)]
struct SearchEngine {
    name: String,
    url: String,
}
#[derive(Deserialize, Serialize, Debug)]
struct Bookmarks {
    show_bookmarks: bool,
    bookmarks: Vec<Bookmark>
}
#[derive(Deserialize, Serialize, Debug)]
struct Bookmark {
    name: String,
    url: String,
}
#[derive(Deserialize, Serialize, Debug)]
struct Weather {
    show_weather: bool
}
#[derive(Deserialize, Serialize, Debug)]
struct DateTime {
    show_date: bool,
    show_time: bool,
    format: String,
}
#[derive(Deserialize, Serialize, Debug)]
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

fn get_mime(path: &String) -> String {
    mime_guess::from_path(path.trim())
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
            let show_hero_image: String = if config.hero.show_hero_image {String::from("/hero_image")} else {String::new()};
            let hero_text_above = if config.hero.hero_text_above && config.hero.show_hero_text {String::from("block")} else {String::from("hidden")};
            let hero_margin: String = if config.hero.show_hero_image || config.hero.show_hero_text {String::from("h-6")} else {String::new()};
            let hero_margin_above: String = if config.hero.show_hero_image && config.hero.show_hero_text && config.hero.hero_text_above {String::from("h-4")} else {String::new()};
            let background = if !config.appearence.show_background_image {config.appearence.background_color.clone()} else {String::from(r#"url("/background_image") center / cover no-repeat"#)};
            
            let cshow_search = if config.search.show_search {String::from("checked")} else {String::new()};
            let cshow_bookmarks = if config.bookmarks.show_bookmarks {String::from("checked")} else {String::new()};
            let cshow_weather = if config.weather.show_weather {String::from("checked")} else {String::new()};
            let cshow_date = if config.datetime.show_date {String::from("checked")} else {String::new()};
            let cshow_time = if config.datetime.show_time {String::from("checked")} else {String::new()};
            let cshow_hero_text = if config.hero.show_hero_text {String::from("checked")} else {String::new()};
            let cshow_hero_image = if config.hero.show_hero_image {String::from("checked")} else {String::new()};
            let chero_text_above: String = if config.hero.hero_text_above {String::from("checked")} else {String::new()};

            if let Ok(s) = t.render(context!(
                text_color => config.appearence.text_color.as_str(),
                show_search => show_search,
                show_bookmarks => show_bookmarks,
                page_name => config.general.page_name.as_str(),
                accent => config.appearence.accent_color.as_str(),
                secondary => config.appearence.secondary_color.as_str(),
                background => background,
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
                hero_text_above => hero_text_above,
                hero_margin_above => hero_margin_above,
                config => Value::from(Serde(&config)),
                cshow_search => cshow_search,
                cshow_bookmarks => cshow_bookmarks,
                cshow_weather => cshow_weather,
                cshow_time => cshow_time,
                cshow_date => cshow_date,
                cshow_hero_text => cshow_hero_text,
                cshow_hero_image => cshow_hero_image,
                chero_text_above => chero_text_above,
            )) { Some(s) } else { None }
        } else { None }
    } else { None }
}

fn write_to_toml(json: &serde_json::Value) {
    if let Some(pd) = ProjectDirs::from("dev",  "q4r", "homepage") {
        let d = pd.config_dir();
        let toml = toml::to_string_pretty(json).expect("Error: Failed to convert JSON to TOML");
        std::fs::write(d.join("homepage.toml"), toml).expect("Error: Failed to write config to homepage.toml");
    }
}

fn start_server() -> bool {
    let mut restart = false;
    let config = read_config();
    if !config.is_none() {
        let html = build_html(config.as_ref().unwrap());
        if !html.is_none() {
            // bit of serving stuff
            let server = Server::http("127.0.0.1:8000").map_err(std::io::Error::other).expect("Error: Failed to start server.");
            for mut request in server.incoming_requests() {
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
                    "/hero_image" => request.respond(Response::from_file(File::open(&Path::new(&config.as_ref().unwrap().hero.hero_image.trim())).expect("Error: Failed to read hero_image"))
                        .with_header(Header::from_bytes(
                                     "Content-Type",
                         get_mime(&config.as_ref().unwrap().hero.hero_image),
                        ).unwrap())).unwrap(),
                    "/background_image" => request.respond(Response::from_file(File::open(&Path::new(&config.as_ref().unwrap().appearence.background_image.trim())).expect("Error: Failed to read backround_image"))
                        .with_header(Header::from_bytes(
                                     "Content-Type",
                                     get_mime(&config.as_ref().unwrap().appearence.background_image),
                        ).unwrap())).unwrap(),
                    "/api/update_toml" => {
                        // js post -> const data -> body -> serialize to toml -> reload config -> refresh page
                        let mut body = String::new();
                        request.as_reader().read_to_string(&mut body).unwrap();
                        write_to_toml(&serde_json::from_str(body.as_str()).expect("Error: Failed to serialize settings JSON"));
                        request.respond(
                            Response::empty(200)
                        ).unwrap();
                        restart = true;
                        break
                    }
                    _ => request.respond(Response::from_string("Not Found").with_status_code(404)).unwrap(),
                } 
            }
        } else {
            println!("Error: Failed to build html. Check that homepage.toml exists and is properly formated.");
        }
    } else {
        println!("Error: Failed to read config. Check that homepage.toml exists and is properly formated.");
    }
    restart
}

fn main() {
    // TODO: Vector support in settings, custom fonts, rotating hero text, Search, and favicons
    // to add config options:
    // 1) add fields to the Config struct
    // 2) add fields to the config object in index
    // 3) add a menu to the settings dialog
    // 4) add values to build_html()
    // 5) add keys to homepage.toml
    while start_server() != false {}
}
