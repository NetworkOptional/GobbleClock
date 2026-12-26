# Changelog

Gobble Clock follows semantic versioning. Versions below 1.0.0 are pre-release builds.

## 1.2.3

- Settings is regrouped into two columns: Preferences with the advanced cooking method beneath on the left, App updates and About on the right, so every card is visible without scrolling

## 1.2.2

- Update awareness in Settings: a manual Check now button and optional automatic checks once a day or once a week, off by default. The first check asks for explicit network approval and withdrawal turns automatic checks back off. The check reads the public GitHub release listing and nothing more: it never downloads, never installs and sends nothing about you. Downloading, checksum verification and installing stay manual and deliberate, because an update channel that fetches code on its own is how supply chain attacks succeed
- A gold vX.Y.Z available note appears in the header when a newer release exists and opens the release page in the browser
- The Windows build now ships only the NSIS per-user installer. The MSI is dropped

## 1.2.1

- The app ID is now com.networkoptional.gobbleclock. On first start, Gobble Clock copies settings, history and a cook in progress from com.thecaptaindumbass.gobbleclock or dev.quietwire.gobbleclock and leaves the old folders as backups
- Project links and package metadata now use Network Optional and networkoptional.com

## 1.2.0

- Stuffing choice on the Plan tab: no stuffing, in a separate dish or inside the turkey
- In a separate dish: the stuffing bakes at 350°F for 45 minutes after the turkey comes out, and the rest gets longer to fit. Both are settings, and the oven can't be set below 325°F
- Inside the turkey: USDA's stuffed turkey method at 325°F with USDA's times for whole turkeys of 8 to 24 pounds and breasts of 6 to 8 pounds, with a check of the turkey and the stuffing
- A Recipe tab FAQ explains why Gobble Clock doesn't stuff the turkey, with links to USDA and the stuffing recipe
- The app ID is now com.thecaptaindumbass.gobbleclock. On first start, Gobble Clock copies settings, history and a cook in progress from the old dev.quietwire.gobbleclock folder and leaves the old folder as a backup

## 1.1.2

Security update.

- sha2 is updated to 0.11.3, since 0.11.2 was withdrawn from crates.io
- The Windows build workflow pins every action to a commit
- Dates and times now use jiff instead of chrono, which is no longer maintained. Saved settings, history and cooks load as before
- A cargo-deny policy checks crate sources, licenses and advisories

## 1.1.1

Security fix.

- Tauri is updated to 2.13, which moves the Linux window toolkit to glib 0.22 and fixes GHSA-wrw7-89jp-8q8g
- On Linux the save dialog is now the desktop's own file picker

## 1.1.0

- Windows 11 support with a setup program that installs for the current user and an MSI
- Windows installers are built on GitHub Actions for every release
- Settings has a new button that opens the Gobble Clock website
- The package homepage is now the Gobble Clock website

## 1.0.0

First public release.

- New Reset button on the Plan tab that clears the weight and puts the day, carving time and checkboxes back to the defaults. It is grayed out while a cook is running or when there is nothing to reset
- Settings shows the app version and has a button that opens the Gobble Clock GitHub page
- Settings and carving dates that could not come from the Settings screen, such as a hand edited file, are refused with a clear message instead of producing a broken schedule
- Recipe links open through the Tauri opener and only the three recipe pages are allowed
- Reminders keep running even if an earlier error left the app data locked
- Windows 11 installer configuration with a Windows reminder sound

## 0.1.3

- New Thawing button in the planner with the refrigerator thaw times table, your turkey's thaw date and safety tips
- New Recipe tab that credits howtocookathanksgivingturkey.com, links to the recipe, the roasting time chart and the convection page, and sums up the tips in short form

## 0.1.2

- New "Turkey breast only" option for a breast with no legs or wings. The method and times stay the same, the thermometer check is the breast only at 170°F and there is an extra temperature check 30 minutes before it comes out
- The breast only choice is saved in history and shown on the printout and exports

## 0.1.1

- The weight box now accepts decimals such as 7.35. A comma also works as the decimal point

## 0.1.0

- Plan every step of a slow cooked turkey from its weight and carving time
- Recipe defaults from howtocookathanksgivingturkey.com: 475°F for 20 minutes, then 250°F at 20 minutes per pound with the door closed
- Weights round to the nearest pound: under half rounds down, half or more rounds up
- Thermometer reminder on every schedule, printout and export: 170°F breast, 180°F thigh
- Live countdown with desktop notifications and a chime at every step, resumed after a restart
- One page printable refrigerator checklist, text export and calendar export with alarms
- Thaw planner, fresh turkey mode, optional wiggle room and lid options
- History with ratings and notes, seeded with 2020, 2021, 2024 and 2025 from the spreadsheet
- °F or °C, lb or kg, light, dark and system themes
- Advanced method times with Reset to recipe
