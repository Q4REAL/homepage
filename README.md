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
# All Options Explained
- **Note**: All paths must be absolute (eg, /home/bob/image.png rather than ~/image.png)
## General
- **Page Name**: The name of the homepage tab.
- **Favicon**: The icon to show on the tab.
- **Port**: the port the server will use (localhost:\<port>).
- **Autostart**: whether the server should start automatically on login.
## Appearence
- **Button Border Size**: The size of the border of buttons in pixels. 0 for no border.
- **Container Border Size**: The size of the border of containers and cards in pixels. 0 for no border.
- **Background Color**: Exactly what it says. Accepts any css color (hex codes, rgb, gradients).
- **Primary Color**: The color of buttons and bookmarks. Accepts any css color (hex codes, rgb, gradients).
- **Secondary Color**: The color of containers and cards. Accepts any css color (hex codes, rgb, gradients).
- **Accent Color**: The color of borders. Accepts any css color (hex codes, rgb, gradients).
- **Background Image**: The path to the image you wish to use as a background. Does not automatically take effect.
- **Use Image Instead of Color**: Uses the specified image instead of a color for the background.
- **Container Border Style**: The border style of containers and cards. Accepts any CSS border style.
- **Button Border Style**: The border style of Buttons. Accepts any CSS border style.
## Search
- **Show Search**: Whether to show or hide search.
- **Search Engine URL**: The url for the search engine the search bar will use. The text entered into the bar is escaped and concatinated onto this url. Search urls usually end in ?q= (eg, https://google.com/?q=).
- **Search Margin Size**: The size of the margin above the search bar, in pixels. Only takes effect if something is above it.
## Bookmarks
- **Show Bookmarks**: Whether to show or hide bookmarks.
- **Bookmarks**: The list of bookmarks. In the TOML, this is written as an array of arrays where each inner array contains two strings, a bookmark name and a url. In the settings menu, it is written as \<bookmark-name>\<comma>\<url>\<semicolon>.
- **Bookmarks Margin Size**: The size of the margin above the bookmarks, in pixels. Only takes effect if something is above it.
- **Carded**: Whether to draw a container around the bookmarks.
## Date, Time, and Weather
- **Show Weather**: Whether to show weather. Weather is provided by OpenMeteo.
- **Show Time**: Whether to show the time.
- **Show Date**: Whether to show the date.
- **Date Format**: The format of the date widget. Accepts these options: Full (Wednesday, October 5, 1999), Long (October 5, 1999), Medium (Oct 5, 1999), Short (10/5/99).
- **Time Format**: The format of the time widget. Accepts these options: Full (12:03:45 AM Greenwitch Mean Time), long (12:03:45 AM GMT), Medium (12:03:25 AM), Short (12:03 AM).

## Hero
## Fonts

# Comming Soon
