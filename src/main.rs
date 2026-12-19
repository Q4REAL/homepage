use tiny_http::{Header, Response, Server};
const INDEX: &str = include_str!("../index.html");
const CSS: &str = include_str!("../output.css");

use serde::{Deserialize, Serialize};
use directories::ProjectDirs;
use minijinja::{Environment, Value, context, value::Serde};

use auto_launch::AutoLaunchBuilder;
use std::{path::Path, fs::File};

#[derive(Deserialize, Serialize, Debug)]
struct Config {
    general: General,
    appearence: Appearence,
    search: Search,
    bookmarks: Bookmarks,
    dtw: DTW,
    hero: Hero,
    fonts: Fonts,
}
#[derive(Deserialize, Serialize, Debug)]
struct General {
    page_name: String,
    favicon: String,
    port: String,
    autolaunch: bool,
}
#[derive(Deserialize, Serialize, Debug)]
struct Appearence {
    button_border: u32,
    container_border: u32,
    background_color: String,
    primary_color: String,
    secondary_color: String,
    accent_color: String,
    show_background_image: bool,
    background_image: String,
    container_border_style: String,
    button_border_style: String,
    
    dtw_card_radius: u32,
    hero_card_radius: u32,
    hero_image_radius: u32,
    bookmarks_radius: u32,
    bookmarks_card_radius: u32,
    search_bar_radius: u32,
    settings_radius: u32,
}
#[derive(Deserialize, Serialize, Debug)]
struct Search {
    search_margin: u32,
    show_search: bool,
    search_engine: String
}
#[derive(Deserialize, Serialize, Debug)]
struct Bookmarks {
    bookmarks_margin: u32,
    show_bookmarks: bool,
    bookmarks: Vec<Bookmark>,
    carded: bool,
}
#[derive(Deserialize, Serialize, Debug)]
struct Bookmark {
    name: String,
    url: String,
}
#[derive(Deserialize, Serialize, Debug)]
struct DTW {
    dtw_margin: u32,
    show_date: bool,
    show_time: bool,
    show_weather: bool,
    date_format: String,
    time_format: String,
    date_location: String,
    weather_location: String,
    time_location: String,
    hour24: bool,
    show_separators: bool,
    carded: bool,
}
#[derive(Deserialize, Serialize, Debug)]
struct Hero {
    hero_margin: u32,
    hero_margin_above: u32,
    show_hero_text: bool,
    show_hero_image: bool,
    hero_image: String,
    hero_text: String,
    hero_text_above: String,
    show_hero_text_above: bool,
    carded: bool,
    hero_image_size: u32,
    rotate_hero: bool,
    rotate_hero_above: bool,
    rotate_hero_set: Vec<String>,
    rotate_hero_above_set: Vec<String>,
}
#[derive(Deserialize, Serialize, Debug)]
struct Fonts {
    dtw_font: String,
    hero_font: String,
    hero_font_above: String,
    text_font: String,
    dtw_font_size: u32,
    text_color: String,
    text_size: u32,
    hero_text_above_size: u32,
    hero_text_size: u32,
    dtw_font_color: String,
    hero_text_above_color: String,
    hero_text_color: String,
}
#[derive(Serialize)]
struct Checks {
    cshow_search: String,
    cshow_bookmarks: String,
    cshow_weather: String,
    cshow_date: String,
    cshow_time: String,
    cshow_hero_text: String,
    cshow_hero_text_above: String,
    cshow_hero_image: String,
    cshow_separators: String,
    chour24: String,
    cbookmarks_carded: String,
    chero_carded: String,
    cdtw_carded: String,
    cshow_background_image: String,
    cautolaunch: String,
    crotate_hero: String,
    crotate_hero_above: String,
}
#[derive(Serialize)]
struct Shows {
    separators: Separators,
    margins: Margins,
    others: ShowsOthers,
}
#[derive(Serialize)]
struct Separators {
    show_separator_tr1: String,
    show_separator_tr2: String,
    show_separator_bl1: String,
    show_separator_bl2: String,
    show_separator_br1: String,
    show_separator_br2: String,
    show_separator_cm1: String,
    show_separator_cm2: String,
    show_separator_bm1: String,
    show_separator_bm2: String,
    show_separator_tm1: String,
    show_separator_tm2: String,
}
#[derive(Serialize)]
struct Margins {
    dtw_margin: u32,
    bookmarks_margin: u32,
    search_margin: u32,
    hero_margin: u32,
    hero_margin_above: u32,
}
#[derive(Serialize)]
struct ShowsOthers {
    show_search: String,
    show_hero_text: String,
    show_bookmarks: String,
    show_hero_image: String,
    show_hero_text_above: String,
    hero_image_size: u32,
}
#[derive(Serialize)]
struct Carded {
    hero: String,
    bookmarks: String,
    cm: String,
    tr: String,
    tm: String,
    bm: String,
    br: String,
    bl: String,
}

// locates the apropriate config folder and loads the TOML it as a struct.
fn read_config() -> Option<Config> {
    if let Some(pd) = ProjectDirs::from("dev",  "q4r", "homepage") {
        let d = pd.config_dir();
        if let Ok(t) = std::fs::read_to_string(d.join("homepage.toml")) {
            if toml::from_str::<Config>(&t).is_err() { println!("Config Error: {}", toml::from_str::<Config>(&t).unwrap_err().message())}
            if let Ok(c) = toml::from_str(&t) { Some(c) } else { None }
        } else {
            None
        }
    } else {
        None
    }
}

fn get_mime(path: &String) -> String {
    mime_guess::from_path(path.trim()).first_or_octet_stream().to_string()
}

fn enable_auto_launch(config: &Config) {
    let current_exe = std::env::current_exe().expect("Error: Failed to get current exec");
    let app_path = current_exe.to_str().expect("Error: Failed to convert exec string to path");

    let auto = AutoLaunchBuilder::new()
        .set_app_name("my-app")
        .set_app_path(app_path)
        .build().expect("Error: Failed to define autolaunch");
    
    if config.general.autolaunch && !auto.is_enabled().expect("Error: failed to check autolaunch status") {
        auto.enable().expect("Error: Failed to enable autolaunch");
    } else if !config.general.autolaunch && auto.is_enabled().expect("Error: failed to check autolaunch status") {
        auto.disable().expect("Error: Failed to disable autolooad");
    }
}

// fill in the HTML template using minijinja and the TOML config
fn build_html(config: &Config) -> Option<String> {
    let mut env = Environment::new();
    if let Ok(_) = env.add_template("index.html", INDEX) {
        if let Ok(t) = env.get_template("index.html") {
            let background = if !config.appearence.show_background_image {config.appearence.background_color.clone()} else {String::from(r#"url("/background_image") center / cover no-repeat"#)};
            let comma_bookmarks = {
                    let mut str = String::new();
                    for i1 in &config.bookmarks.bookmarks {
                        str += &format!("{}, {}", i1.name, i1.url);
                        str.push(';');
                        str.push(' ');
                    }
                    str
            };
            let pipe_hero = {
                let mut str = String::new();
                for i in &config.hero.rotate_hero_set {
                    str += &format!("{} | ", i);
                }
                str
            };
            let pipe_hero_above = {
                let mut str = String::new();
                for i in &config.hero.rotate_hero_above_set {
                    str += &format!("{} |", i);
                }
                str
            };
            let others = ShowsOthers {
                show_search: if config.search.show_search {String::from("flex")} else {String::from("hidden")},
                show_hero_text: if config.hero.show_hero_text {String::from("block")} else {String::from("hidden")},
                show_bookmarks: if config.bookmarks.show_bookmarks {String::from("flex")} else {String::from("hidden")},
                show_hero_image: if config.hero.show_hero_image {String::from("/hero_image")} else {String::new()},
                show_hero_text_above:  if config.hero.show_hero_text_above {String::from("block")} else {String::from("hidden")},
                hero_image_size: if !config.hero.show_hero_image {0} else {config.hero.hero_image_size},
            };
            let checks = Checks {
                cshow_search: if config.search.show_search {String::from("checked")} else {String::new()},
                cshow_background_image: if config.appearence.show_background_image {String::from("checked")} else {String::new()},
                cshow_bookmarks: if config.bookmarks.show_bookmarks {String::from("checked")} else {String::new()},
                cshow_weather: if config.dtw.show_weather {String::from("checked")} else {String::new()},
                cshow_date: if config.dtw.show_date {String::from("checked")} else {String::new()},
                cshow_time: if config.dtw.show_time {String::from("checked")} else {String::new()},
                cshow_hero_image: if config.hero.show_hero_image {String::from("checked")} else {String::new()},
                cshow_separators: if config.dtw.show_separators {String::from("checked")} else {String::new()},
                cshow_hero_text: if config.hero.show_hero_text {String::from("checked")} else {String::new()},
                cshow_hero_text_above: if config.hero.show_hero_text_above {String::from("checked")} else {String::new()},
                chour24: if config.dtw.hour24 {String::from("checked")} else {String::new()},
                cbookmarks_carded: if config.bookmarks.carded {String::from("checked")} else {String::new()},
                cdtw_carded: if config.dtw.carded {String::from("checked")} else {String::new()},
                chero_carded: if config.hero.carded {String::from("checked")} else {String::new()},
                cautolaunch: if config.general.autolaunch {String::from("checked")} else {String::new()},
                crotate_hero: if config.hero.rotate_hero {String::from("checked")} else {String::new()},
                crotate_hero_above: if config.hero.rotate_hero_above {String::from("checked")} else {String::new()},
            };
            let separators = Separators {
                show_separator_tr1: if config.dtw.show_separators && (config.dtw.show_time && config.dtw.time_location == String::from("top-right")) && ((config.dtw.show_date && config.dtw.date_location == String::from("top-right")) || (config.dtw.show_weather && config.dtw.weather_location == String::from("top-right"))) {String::new()} else {String::from("hidden")},
                show_separator_tr2: if config.dtw.show_separators && (config.dtw.show_date && config.dtw.date_location == String::from("top-right")) && (config.dtw.show_weather && config.dtw.weather_location == String::from("top-right")) {String::new()} else {String::from("hidden")},
                show_separator_bl1: if config.dtw.show_separators && (config.dtw.show_time && config.dtw.time_location == String::from("bottom-left")) && ((config.dtw.show_date && config.dtw.date_location == String::from("bottom-left")) || (config.dtw.show_weather && config.dtw.weather_location == String::from("bottom-left"))) {String::new()} else {String::from("hidden")},
                show_separator_bl2: if config.dtw.show_separators && (config.dtw.show_date && config.dtw.date_location == String::from("bottom-left")) && (config.dtw.show_weather && config.dtw.weather_location == String::from("bottom-left")) {String::new()} else {String::from("hidden")},
                show_separator_br1: if config.dtw.show_separators && (config.dtw.show_time && config.dtw.time_location == String::from("bottom-right")) && ((config.dtw.show_date && config.dtw.date_location == String::from("bottom-right")) || (config.dtw.show_weather && config.dtw.weather_location == String::from("bottom-right"))) {String::new()} else {String::from("hidden")},
                show_separator_br2: if config.dtw.show_separators && (config.dtw.show_date && config.dtw.date_location == String::from("bottom-right")) && (config.dtw.show_weather && config.dtw.weather_location == String::from("bottom-right")) {String::new()} else {String::from("hidden")},
                show_separator_cm1: if config.dtw.show_separators && (config.dtw.show_time && config.dtw.time_location == String::from("center-middle")) && ((config.dtw.show_date && config.dtw.date_location == String::from("center-middle")) || (config.dtw.show_weather && config.dtw.weather_location == String::from("center-middle"))) {String::new()} else {String::from("hidden")},
                show_separator_cm2: if config.dtw.show_separators && (config.dtw.show_date && config.dtw.date_location == String::from("center-middle")) && (config.dtw.show_weather && config.dtw.weather_location == String::from("center-middle")) {String::new()} else {String::from("hidden")},
                show_separator_bm1: if config.dtw.show_separators && (config.dtw.show_time && config.dtw.time_location == String::from("bottom-middle")) && ((config.dtw.show_date && config.dtw.date_location == String::from("bottom-middle")) || (config.dtw.show_weather && config.dtw.weather_location == String::from("bottom-middle"))) {String::new()} else {String::from("hidden")},
                show_separator_bm2: if config.dtw.show_separators && (config.dtw.show_date && config.dtw.date_location == String::from("bottom-middle")) && (config.dtw.show_weather && config.dtw.weather_location == String::from("bottom-middle")) {String::new()} else {String::from("hidden")},
                show_separator_tm1: if config.dtw.show_separators && (config.dtw.show_time && config.dtw.time_location == String::from("top-middle")) && ((config.dtw.show_date && config.dtw.date_location == String::from("top-middle")) || (config.dtw.show_weather && config.dtw.weather_location == String::from("top-middle"))) {String::new()} else {String::from("hidden")},
                show_separator_tm2: if config.dtw.show_separators && (config.dtw.show_date && config.dtw.date_location == String::from("top-middle")) && (config.dtw.show_weather && config.dtw.weather_location == String::from("top-middle")) {String::new()} else {String::from("hidden")}
            };
            let margins = Margins {
                dtw_margin: if (
                    (config.dtw.time_location.to_lowercase() == String::from("center-middle") && config.dtw.show_time) && 
                    (config.dtw.date_location.to_lowercase() == String::from("center-middle") && config.dtw.show_date) && 
                    (config.dtw.weather_location.to_lowercase() == String::from("center-middle") && config.dtw.show_weather)) && 
                    (config.bookmarks.show_bookmarks || config.search.show_search || 
                    config.hero.show_hero_text || config.hero.show_hero_text_above || config.hero.show_hero_image) 
                    {config.dtw.dtw_margin} else {0},
                bookmarks_margin: if config.bookmarks.show_bookmarks && (config.search.show_search || config.hero.show_hero_text || config.hero.show_hero_text_above || config.hero.show_hero_image) {config.bookmarks.bookmarks_margin} else {0},
                search_margin: if config.search.show_search && (config.hero.show_hero_text || config.hero.show_hero_text_above || config.hero.show_hero_image) {config.search.search_margin} else {0},
                hero_margin: if config.hero.show_hero_text && (config.hero.show_hero_image || config.hero.show_hero_text_above) { config.hero.hero_margin} else {0},
                hero_margin_above: if config.hero.show_hero_image && config.hero.show_hero_text_above {config.hero.hero_margin_above} else {0}
            };
            let carded = Carded {
                hero: if (config.hero.show_hero_image || config.hero.show_hero_text || config.hero.show_hero_text_above) && config.hero.carded {String::from("container  p-2 pb-3")} else {String::new()},
                bookmarks: if config.bookmarks.show_bookmarks && config.bookmarks.carded {String::from("container p-2")} else {String::new()},
                cm: if config.dtw.carded && (
                    (config.dtw.show_date && config.dtw.date_location.to_lowercase() == String::from("center-middle")) || 
                    (config.dtw.show_time && config.dtw.time_location.to_lowercase() == String::from("center-middle")) || 
                    (config.dtw.show_weather && config.dtw.weather_location.to_lowercase() == String::from("center-middle"))) 
                    {String::from("container p-2 pt-1")} else {String::new()},
                tr: if config.dtw.carded && (
                    (config.dtw.show_date && config.dtw.date_location.to_lowercase() == String::from("top-right")) || 
                    (config.dtw.show_time && config.dtw.time_location.to_lowercase() == String::from("top-right")) || 
                    (config.dtw.show_weather && config.dtw.weather_location.to_lowercase() == String::from("top-right"))) 
                    {String::from("container p-2 pt-1")} else {String::new()},
                tm: if config.dtw.carded && (
                    (config.dtw.show_date && config.dtw.date_location.to_lowercase() == String::from("top-middle")) || 
                    (config.dtw.show_time && config.dtw.time_location.to_lowercase() == String::from("top-middle")) || 
                    (config.dtw.show_weather && config.dtw.weather_location.to_lowercase() == String::from("top-middle"))) 
                    {String::from("container p-2 pt-1")} else {String::new()},
                bm: if config.dtw.carded && (
                    (config.dtw.show_date && config.dtw.date_location.to_lowercase() == String::from("bottom-middle")) || 
                    (config.dtw.show_time && config.dtw.time_location.to_lowercase() == String::from("bottom-middle")) || 
                    (config.dtw.show_weather && config.dtw.weather_location.to_lowercase() == String::from("bottom-middle"))) 
                    {String::from("container p-2 pt-1")} else {String::new()},
                br: if config.dtw.carded && (
                    (config.dtw.show_date && config.dtw.date_location.to_lowercase() == String::from("bottom-right")) || 
                    (config.dtw.show_time && config.dtw.time_location.to_lowercase() == String::from("bottom-right")) || 
                    (config.dtw.show_weather && config.dtw.weather_location.to_lowercase() == String::from("bottom-right"))) 
                    {String::from("container p-2 pt-1")} else {String::new()},
                bl: if config.dtw.carded && (
                    (config.dtw.show_date && config.dtw.date_location.to_lowercase() == String::from("bottom-left")) || 
                    (config.dtw.show_time && config.dtw.time_location.to_lowercase() == String::from("bottom-left")) || 
                    (config.dtw.show_weather && config.dtw.weather_location.to_lowercase() == String::from("bottom-left"))) 
                    {String::from("container p-2 pt-1")} else {String::new()},
            };
            if let Ok(s) = t.render(context!(
                shows => Value::from(Serde(&Shows { separators: separators, margins: margins, others: others})),
                checks => Value::from(Serde(&checks)),
                carded => Value::from(Serde(&carded)),
                config => Value::from(Serde(config)),
                background => background,
                comma_bookmarks => comma_bookmarks,
                pipe_hero => pipe_hero,
                pipe_hero_above => pipe_hero_above,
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
            enable_auto_launch(config.as_ref().unwrap());
            // bit of serving stuff
            let server = Server::http(format!("127.0.0.1:{}", config.as_ref().unwrap().general.port)).map_err(std::io::Error::other).expect("Error: Failed to start server.");
            println!("Server Started Succesfully");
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
                    "/update_toml" => {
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
                    "/fav" =>{
                        if config.as_ref().unwrap().general.favicon.trim().is_empty() {
                            request.respond(Response::from_string("Not Found").with_status_code(404)).unwrap()
                        } else {
                            request.respond(Response::from_file(File::open(&Path::new(&&config.as_ref().unwrap().general.favicon.trim())).expect("Error: Failed to read favicon"))
                                .with_header(Header::from_bytes(
                                             "Content-Type",
                                             get_mime(&config.as_ref().unwrap().general.favicon),
                                ).unwrap())).unwrap();
                        }
                    }
                    "/dtw_font" => {
                        if config.as_ref().unwrap().fonts.dtw_font.trim().is_empty() {
                            request.respond(Response::from_string("Not Found").with_status_code(404)).unwrap()
                        } else {
                            request.respond(Response::from_file(File::open(&Path::new(&&config.as_ref().unwrap().fonts.dtw_font.trim())).expect("Error: Failed to read dtw_font"))
                                .with_header(Header::from_bytes(
                                             "Content-Type",
                                             get_mime(&config.as_ref().unwrap().fonts.dtw_font),
                                ).unwrap())).unwrap();
                        }
                    }
                    "/hero_font" => {
                        if config.as_ref().unwrap().fonts.hero_font.trim().is_empty() {
                            request.respond(Response::from_string("Not Found").with_status_code(404)).unwrap()
                        } else {
                            request.respond(Response::from_file(File::open(&Path::new(&&config.as_ref().unwrap().fonts.hero_font.trim())).expect("Error: Failed to read hero_font"))
                                .with_header(Header::from_bytes(
                                             "Content-Type",
                                             get_mime(&config.as_ref().unwrap().fonts.hero_font),
                                ).unwrap())).unwrap();
                        }
                    }
                    "/hero_font_above" => {
                        if config.as_ref().unwrap().fonts.hero_font_above.trim().is_empty() {
                            request.respond(Response::from_string("Not Found").with_status_code(404)).unwrap()
                        } else {
                            request.respond(Response::from_file(File::open(&Path::new(&&config.as_ref().unwrap().fonts.hero_font_above.trim())).expect("Error: Failed to read hero_font_above"))
                                .with_header(Header::from_bytes(
                                             "Content-Type",
                                             get_mime(&config.as_ref().unwrap().fonts.hero_font_above),
                                ).unwrap())).unwrap();
                        }
                    }
                    "/text_font" => {
                        if config.as_ref().unwrap().fonts.text_font.trim().is_empty() {
                            request.respond(Response::from_string("Not Found").with_status_code(404)).unwrap()
                        } else {
                            request.respond(Response::from_file(File::open(&Path::new(&&config.as_ref().unwrap().fonts.text_font.trim())).expect("Error: Failed to read text_font"))
                                .with_header(Header::from_bytes(
                                             "Content-Type",
                                             get_mime(&config.as_ref().unwrap().fonts.text_font),
                                ).unwrap())).unwrap();
                        }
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
    // to add config options:
    // 1) add fields to the Config struct
    // 2) add fields to the config object in index
    // 3) add a menu to the settings dialog
    // 4) add values to build_html()
    // 5) add keys to homepage.toml
    while start_server() != false {}
}
