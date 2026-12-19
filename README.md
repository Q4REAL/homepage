<div align="center">
    <img src="images/midnight.png" style="width: 200px;">
    <img src="images/city.png" style="width: 200px;">
    <img src="images/alps.png" style="width: 200px;">
</div>

# Homepage: A little localhost homepage for your browser. 
Homepage is a highly cusomizable new tab page for your browser. It's meant to replace the default Safari/Chrome/Firefox new tab page, all of which provide no more than a few toggles to turn of one or two widgets. Homepage, on the other hand, lets you change everything from the widget locations to the margins between components. It runs as a single microscopic binary that serves the homepage on a port of your choice. You then use an extension (or in the case of safari, a built in feature) to set localhost:\<homepageport> as your new tab page. Homepage includes a search bar, bookmarks, weather, time, date, hero images/text, and customization through a TOML or a settings page, with more widgets comming soon. Almost everything can be customized, from background images, fine-grained font and color controls, element margins, border styles, and widget locations.

# Getting Started
## Installation
Head over to the releases page to download the latest release for your OS. Extract the binary and create a homepage.toml file in your OS's configuration folder:

Linux: /home/\<username>/.config/homepage/

Windows: C:\\Users\\\<username>\\AppData\\Roaming\\q4r\\homepage\\

MacOS: /Users/\<username>/Library/Application Support/dev.q4r.homepage/
## Configuration
Homepage *must* have all of it's configuration options inside the toml or it will not run. The "All Options Explained" section contains information on all possible options, and the example toml in this repo contains a template to build off of. You can modify your config from the file or the built in settings manager.
## Setting Homepage as the New Tab
In order to set Homepage as your new tab URL, you may need to download a extension.
### Chromium-based (Google Chrome, Brave, Edge)
Download [Custom New Tab URL](https://chromewebstore.google.com/detail/mmjbdbjnoablegbkcklggeknkfcjkjia). Select the extension and enter your Homepage url (localhost:\<homepage-port>).
### Firefox-based (Firefox, Zen, Librewolf)
Download [New Tab Overide](https://addons.mozilla.org/en-US/firefox/addon/new-tab-overide). Select the extension and enter your Homepage url (localhost:\<homepage-port>).
### Safari
Safari has native support for this. Open safari and select Safari -> Settings -> General. Find the "Homepage" field and enter your Homepage url (localhost:\<homepage-port>).
# All Options Explained
- **Note**: All paths must be absolute (eg, /home/bob/image.png rather than ~/image.png)
## General
- **Page Name (page_name)**: The name of the homepage tab.
- **Favicon (favicon)**: The icon to show on the tab.
- **Port (port)**: the port the server will use (localhost:\<port>).
- **Autostart (autolaunch)**: whether the server should start automatically on login.
## Appearence
- **Button Border Size (button_border)**: The size of the border of buttons in pixels. 0 for no border.
- **Container Border Size (container_border)**: The size of the border of containers and cards in pixels. 0 for no border.
- **Background Color (background_color)**: Exactly what it says. Accepts any css color (hex codes, rgb, gradients).
- **Primary Color (primary_color)**: The color of buttons and bookmarks. Accepts any css color (hex codes, rgb, gradients).
- **Secondary Color (secondary_color)**: The color of containers and cards. Accepts any css color (hex codes, rgb, gradients).
- **Accent Color (accent_color)**: The color of borders. Accepts any css color (hex codes, rgb, gradients).
- **Background Image (background_image)**: The path to the image you wish to use as a background. Does not automatically take effect.
- **Use Image Instead of Color (show_background_image)**: Uses the specified image instead of a color for the background.
- **Container Border Style (container_border_style)**: The border style of containers and cards. Accepts any CSS border style.
- **Button Border Style (button_border_style)**: The border style of Buttons. Accepts any CSS border style.
- **Hero Card Border Radius (hero_card_radius)**: The radius of the border of the hero card in pixels.
- **Hero Image Radius (bookmarks_radius)**: The radius of the border of the hero image in pixels.
- **Bookmarks Border Radius**: The radius of the border of the bookmark buttons in pixels.
- **Bookmarks Card Border Radius (bookmarks_card_radius)**: The radius of the border of the bookmarks card in pixels.
- **Search Bar Border Radius**: The radius of the border of the search bar and its button in pixels.
- **Settings Border Radius (settings_radius)**: The radius of the border of the settings dialog and button in pixels.
## Search
- **Show Search (show_search)**: Whether to show or hide search.
- **Search Engine URL (search_engine)**: The url for the search engine the search bar will use. The text entered into the bar is escaped and concatinated onto this url. Search urls usually end in ?q= (eg, https://google.com/?q=).
- **Search Margin Size (search_margin)**: The size of the margin above the search bar, in pixels. Only takes effect if something is above it.
## Bookmarks
- **Show Bookmarks (show_bookmarks)**: Whether to show or hide bookmarks.
- **Bookmarks (bookmarks)**: The list of bookmarks. In the TOML, this is written as an array of arrays where each inner array contains two strings, a bookmark name and a url. In the settings menu, it is written as \<bookmark-name>\<comma>\<url>\<semicolon>.
- **Bookmarks Margin Size (bookmarks_margin)**: The size of the margin above the bookmarks, in pixels. Only takes effect if something is above it.
- **Carded (carded)**: Whether to draw a container around the bookmarks.
## Date, Time, and Weather
- **Show Weather (show_weather)**: Whether to show weather. Weather is provided by OpenMeteo.
- **Show Time (show_time)**: Whether to show the time.
- **Show Date (show_date)**: Whether to show the date.
- **Show Weather (show_weather)**: Whether to show the weather.
- **Date Format (date_format)**: The format of the date widget. Accepts these options: Full (Wednesday, October 5, 1999), Long (October 5, 1999), Medium (Oct 5, 1999), Short (10/5/99).
- **Time Format (time_format)**: The format of the time widget. Accepts these options: Full (12:03:45 AM Greenwitch Mean Time), long (12:03:45 AM GMT), Medium (12:03:25 AM), Short (12:03 AM).
- **Date Location (date_location)**: The location of the date widget. Accepts "top-middle", "top-right", "center-middle", "bottom-left", "bottom-middle", or "bottom-right".
- **Time Location (time_location)**: The location of the time widget. Accepts "top-middle", "top-right", "center-middle", "bottom-left", "bottom-middle", or "bottom-right".
- **Weather Location (weather_location)**: The location of the weather widget. Accepts "top-middle", "top-right", "center-middle", "bottom-left", "bottom-middle", or "bottom-right".
- **24 Hour Time (hour24)**: Whether to use 24 hour time (sometimes called military time) instead of 12 hour time.
- **Show Separators (show_separators)**: Whether to shoe a vertical bar between dtw widgets when they occupy the same space.
- **DTW Margin Size (dtw_margin)**: The size of the margin above DTW when there is a widget in center-middle. Only takes effect if something is above it.
- **Carded (carded)**: Whether to draw a container around DTW elements.
## Hero
- **Show Hero Text (show_hero_text)**: Whether to show the lower hero text.
- **Hero Text (hero_text)**: The string to be displayed as the lower hero text if it is enabled.
- **Show Hero Text Above (show_hero_text_above)**: Whether to show the upper (above) hero text.
- **Hero Text Above (hero_text_above)**: The string to be displayed as the upper hero text if it is enabled.
- **Show Hero Image (show_hero_image)**: Whether to show the hero image.
- **Hero Image (hero_image)**: The path to the image to use as the hero image.
- **Hero Margin Size (hero_margin)**: The size of the margin above the lower hero text. Only takes effect if something is above it.
- **Hero Margin Above Size (hero_margin_above)**: The size of the margin below the upper hero text.
- **Carded (carded)**: Whether to draw a container around the hero.
- **Hero Image Size (hero_image_size)**: The height, in pixels, of the hero image.
- **Rotating Hero Text (rotate_hero)**: Whether to use the rotating hero text options instead of the previously specified hero text.
- **Rotating Hero Above Text (rotate_hero_set)**: Whether to use the rotating hero above options instead of the previously specified hero above text.
- **Rotating Hero Options (rotate_hero_above)**: The options from which the hero text will be randomly selected if roating hero text is enabled. Written as \<hero-text>\<pipe>\<hero-text>.
- **Rotating Hero Above Options (rotate_hero_above_set)**: The options from which the hero above text will be randomly selected if roating hero above text is enabled. Written as \<hero-text>\<pipe>\<hero-text>.
## Fonts
- **DTW Font (dtw_font)**: The path to the font file (ttf, woff2, otf, etc) that the dtw widgets will use.
- **Hero Font (hero_font)**: The path to the font file (ttf, woff2, otf, etc) that the lower hero text will use.
- **Hero Above Font (hero_font_above)**: The path to the font file (ttf, woff2, otf, etc) that the upper hero text will use.
- **Text Font (text_font)**: The path to the font file (ttf, woff2, otf, etc) that standard text will use.
- **DTW Font Color (dtw_font_color)**: The color of the dtw widgets. Accepts any css color (hex codes, rgb, gradients).
- **Hero Font Color (hero_text_color)**: The color of the lower hero text. Accepts any css color (hex codes, rgb, gradients).
- **Hero Above Font Color (hero_text_above_color)**: The color of the upper hero text. Accepts any css color (hex codes, rgb, gradients).
- **Text Color (text_color)**: The color of standard text. Accepts any css color (hex codes, rgb, gradients).
- **DTW Font Size (dtw_font_size)**: The size of the dtw widgets' font.
- **Hero Font Size (hero_text_size)**: The size of the lower hero text.
- **Hero Above Font Size (hero_text_above_size)**: The size of the upper hero text.
- **Text Size (text_size)**: The size of standard text.
# Comming Soon
Currently, DTW only supports a few spaces, and the rest of the widgets are locked into a center aligment. This was born out of how I originally structured the index.html. In V2, I plan to rip out most of index.html and replace it with a custom component system that will allow most widgets to render in almost any spot, allowing for much greater flexibility.
# Contributing
Open a PR or an Issue if you've found a bug, want to suggest a new feature, or want a configuration option added.