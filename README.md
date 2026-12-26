# Gobble Clock

Network Optional™ desktop app for Windows 11, Debian 13 and Ubuntu that plans every step of a slow cooked Thanksgiving turkey. Enter the weight and the time you want to carve, and Gobble Clock works backward to tell you when to take the turkey out of the refrigerator, when it goes in the oven and when to turn the oven down. It runs entirely on your own machine.

Website: [networkoptional.com/gobbleclock](https://networkoptional.com/gobbleclock/)

## The method

Gobble Clock follows the slow cook method from [howtocookathanksgivingturkey.com](https://howtocookathanksgivingturkey.com/) and the Turkey Schedule spreadsheet it replaces.

1. Take the turkey out of the refrigerator 1 hour before cooking.
2. Prep it for 20 minutes while the oven preheats to 475°F.
3. Roast uncovered at 475°F for 20 minutes.
4. Turn the oven down to 250°F without opening the door. Cook 20 minutes per pound, timed from the moment you turn it down.
5. Put the lid on 15 minutes after turning it down, and take it off for the last 20 minutes to brown.
6. Take it out, check the temperature (170°F breast, 180°F thigh) and rest 20 minutes before carving.

Weights round to the nearest pound for timing: under half a pound rounds down, half a pound or more rounds up. The website recommends this method only for turkeys of 20 pounds or less.

Always check the turkey with a meat thermometer. Timing is a guide. The thermometer is the final word.

## Features

- Full schedule from weight and carving time, with the day shown when a step falls on a different day
- Live countdown, the current pound and a desktop notification with a chime at every step
- A cook in progress survives a restart, and Gobble Clock asks before quitting during a cook
- One page printable checklist for the refrigerator, with a checkbox and time for every step
- Save the checklist as text or as a calendar file with an alarm for every step
- Thaw planner that gives the day to move a frozen turkey to the refrigerator
- Fresh turkey mode with an early temperature check
- Thawing window with refrigerator thaw times and safety tips
- Recipe tab that credits howtocookathanksgivingturkey.com and links to it
- Turkey breast only mode: breast only thermometer check and an early check 30 minutes before it comes out
- Optional wiggle room so the turkey is ready early
- Lid options: cover then brown, covered or uncovered
- Stuffing options: none, baked in a separate dish while the turkey rests, or inside the turkey with USDA's stuffed turkey times
- History of every year with ratings and notes, starting with 2020, 2021, 2024 and 2025 from the spreadsheet
- °F or °C and lb or kg
- Harvest light, fireside dark and system themes
- Advanced method times, with Reset to recipe
- Reset button that puts the plan back to the defaults
- App version and a link to this GitHub page in Settings

## Screenshots

**Plan:** Enter the weight and carving time and the whole day is laid out.

![Plan](docs/screenshots/01-plan.png)

**Cook:** A live countdown to the next step, with a reminder and chime at each one.

![Cook](docs/screenshots/03-cook.png)

**Printed checklist:** One page to hang on the refrigerator or a cabinet.

![Printed checklist](docs/screenshots/08-print.png)

**Stuffing in a separate dish:** The stuffing bakes at 350°F after the turkey comes out, and the turkey rests while it bakes.

![Stuffing in a separate dish](docs/screenshots/09-stuffing-dish.png)

**Stuffed turkey:** USDA's stuffed turkey method at 325°F, with a warning that USDA does not recommend it.

![Stuffed turkey](docs/screenshots/10-stuffed-turkey.png)

**Thawing:** Refrigerator thaw times and the day to move your turkey to the refrigerator.

![Thawing](docs/screenshots/02-thawing.png)

**History:** Every year you cook, with notes and a rating.

![History](docs/screenshots/04-history.png)

**Recipe:** Credit and links to the recipe website, with tips for the day.

![Recipe](docs/screenshots/05-recipe.png)

**Stuffing FAQ:** Why Gobble Clock doesn't stuff the turkey, with links to USDA and the stuffing recipe.

![Stuffing FAQ](docs/screenshots/11-stuffing-faq.png)

**Settings:** Units, theme, sound, the app version and a link to this GitHub page. The recipe times are under Advanced.

![Settings](docs/screenshots/06-settings.png)

**Dark mode:** Light, dark or match the system.

![Dark mode](docs/screenshots/07-dark.png)

## Install

Download the files from the [latest release](https://github.com/NetworkOptional/GobbleClock/releases/latest). `gobbleclock_1.2.3_SHA256SUMS.txt` lists the checksum of each file.

### Debian and Ubuntu

```sh
sudo apt install ./gobbleclock_1.2.3_amd64.deb
```

Your data lives in `~/.local/share/com.networkoptional.gobbleclock`. Removing the package leaves it in place. Version 1.1.2 and earlier kept it in `~/.local/share/dev.quietwire.gobbleclock`. Version 1.2.0 used `~/.local/share/com.thecaptaindumbass.gobbleclock`. The Network Optional™ version copies your settings, history and any cook in progress from the newest old folder on first start and leaves the old folders as backups. Once your history looks right, you can delete the old folders.

### Windows 11

Run `gobbleclock_1.2.3_x64-setup.exe`. It installs for your user only and does not need administrator rights.

The installer is not code signed yet, so Windows may show "Windows protected your PC". Click **More info**, then **Run anyway**.

Your data lives in `%APPDATA%\com.networkoptional.gobbleclock`. Uninstalling leaves it in place. Version 1.1.2 and earlier kept it in `%APPDATA%\dev.quietwire.gobbleclock`. Version 1.2.0 used `%APPDATA%\com.thecaptaindumbass.gobbleclock`. The Network Optional™ version copies your settings, history and any cook in progress from the newest old folder on first start and leaves the old folders as backups. Once your history looks right, you can delete the old data folders. The matching old folders under `%LOCALAPPDATA%` only hold window cache.

## Get new releases

The easiest way is inside the app. Settings has an App updates card with a **Check now** button and optional automatic checks once a day or once a week, off by default. The first check asks for your explicit network approval, a gold note in the header tells you when a newer release exists and the release page opens in your browser. The check only reads the public GitHub release listing: the app never downloads and never installs anything itself. Downloading, verifying the checksums and installing stay manual and deliberate, because an update channel that fetches code on its own is exactly how supply chain attacks succeed. Withdrawing the approval turns automatic checks back off, and without approval the app makes no update check traffic at all.

To hear about new versions outside the app, click **Watch** at the top of the [GitHub page](https://github.com/NetworkOptional/GobbleClock), choose **Custom**, check **Releases** and click **Apply**. You need a free GitHub account. Without one, add the [releases feed](https://github.com/NetworkOptional/GobbleClock/releases.atom) to any feed reader.

If you find Gobble Clock useful, you're welcome to star it on GitHub. Stars help other people find it. Questions, problems and ideas are welcome in [issues](https://github.com/NetworkOptional/GobbleClock/issues).

Gobble Clock never asks for your email. GitHub sends these notifications under its own privacy policy.

## Build

Requirements: Rust stable, the `wasm32-unknown-unknown` target, `trunk`, `tauri-cli` 2 and the Tauri Linux dependencies.

```sh
cargo test --workspace --exclude gc-ui
cd crates/gobbleclock && cargo tauri build
```

The Debian package is written to `target/release/bundle/deb/`. On Windows, `cargo tauri build` writes the setup `.exe` and `.msi` under `target/release/bundle/`.

## Credits

The slow cook method comes from [How to Cook a Thanksgiving Turkey](https://howtocookathanksgivingturkey.com/). All credit for the recipe goes to the site's author. The tips in the app are short summaries in new wording, and the full recipe is on the site. Gobble Clock is an independent app and is not affiliated with or endorsed by the website or its author.

## Food safety

Gobble Clock times the steps, but ovens and turkeys vary. Always check the turkey with a meat thermometer before serving. The app comes with no warranty, as stated in the license.

### Why doesn't Gobble Clock stuff the turkey?

The recipe says not to put stuffing in the turkey, and its times are only for turkeys you do not stuff. Gobble Clock follows the recipe, so its main plan never stuffs the turkey.

There is a food safety reason too. The center of the stuffing has to reach 165°F to be safe. USDA says to cook stuffing in an oven set no lower than 325°F, and the recipe slow cooks at 250°F after a 475°F start. USDA says: "For optimal safety and uniform doneness, cook stuffing separately." Its roasting guide adds: "For optimum safety, stuffing a turkey is not recommended."

- **In a separate dish (recommended):** Gobble Clock bakes the stuffing after the turkey comes out, while the turkey rests, and reminds you to check that the center reads 165°F. The default is 45 minutes at 350°F, from the [Spend With Pennies easy stuffing recipe](https://www.spendwithpennies.com/easy-stuffing-recipe/): 35 minutes covered, then 10 uncovered. Change it in Settings to match your own recipe. A boxed stovetop mix needs no oven, so choose "No stuffing" and follow the box.
- **Inside the turkey (not recommended):** Gobble Clock replaces the recipe with USDA's stuffed turkey method. The oven stays at 325°F the whole time, with USDA's stuffed turkey times. It checks the turkey and the stuffing at the shorter time and plans for the longer one, and the turkey stands 20 minutes before the stuffing comes out. USDA only lists times for whole turkeys of 8 to 24 pounds and turkey breasts of 6 to 8 pounds, so other sizes cannot be planned stuffed.

Sources: [USDA, Turkey Basics: Stuffing](https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/poultry/turkey-basics-stuffing) for the stuffing rules and [USDA, Let's Talk Turkey Roasting](https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/poultry/lets-talk-turkey-roasting) for the stuffed turkey times.

## Code signing

The Windows installers are not code signed, so Windows may show "Windows protected your PC". Before you run one, check it against `gobbleclock_1.2.3_SHA256SUMS.txt` from the same release to make sure it is the file that was published.

## Privacy

Gobble Clock does not send any information to other computers unless you ask it to. The optional update check contacts GitHub for the public release listing and only ever runs after your explicit approval, which you can withdraw in Settings at any time. If the PC does not already have Microsoft's WebView2 runtime, the Windows installer downloads it from Microsoft.

## How this project is made

Gobble Clock is designed and maintained by Dennis Ayotte. He decides what it does and how it works, tests every build on his own homelab and approves every change before it is published. Devin, an AI software engineer from Cognition, assists with development, testing, screenshots and opening requests.

## License

Copyright (C) 2026 Dennis Ayotte. GPL-3.0-or-later. See `LICENSE`.

Network Optional™ is a trademark of Dennis Ayotte. U.S. Trademark Application Serial No. 50280315 is pending.
