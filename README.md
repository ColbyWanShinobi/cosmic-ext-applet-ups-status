# COSMIC UPS Status Applet

A COSMIC DE applet for monitoring UPS (Uninterruptible Power Supply) status using the `pwrstat` command.

## Features

- **Real-time UPS monitoring**: Displays UPS status information in the COSMIC panel
- **Customizable panel display**: Choose which UPS metric to display (Battery Capacity, Load, etc.)
- **Configurable refresh interval**: Set how often to poll UPS status (5s to 2min)
- **Custom panel icon**: Choose from various battery/power emoji icons
- **Detailed popup view**: Click the applet to see all UPS metrics in a popup
- **Quick field selection**: Click any field in the popup to set it as the panel display

## Requirements

- COSMIC Desktop Environment
- `pwrstat` command (CyberPower UPS utilities)
- `sudo` access to run `pwrstat -status`

### Installing pwrstat

For CyberPower UPS devices:

```bash
# Download and install pwrstat from CyberPower's website
# https://www.cyberpowersystems.com/products/software/power-panel-personal/
```

### Configuring sudo access

To allow the applet to run `pwrstat` without password prompts, add this to your sudoers file:

```bash
sudo visudo -f /etc/sudoers.d/pwrstat
```

Add the following line (replace `USERNAME` with your username):

```
USERNAME ALL=(ALL) NOPASSWD: /usr/sbin/pwrstat
```

## Installation

### Build Dependencies

Before building, install the required system libraries:

**Ubuntu/Debian/Pop!_OS:**
```bash
sudo apt install libxkbcommon-dev libwayland-dev libdbus-1-dev pkg-config
```

**Fedora:**
```bash
sudo dnf install libxkbcommon-devel wayland-devel dbus-devel pkg-config
```

**Arch Linux:**
```bash
sudo pacman -S libxkbcommon wayland dbus pkg-config
```

### From Source

1. **Build the applet:**
```bash
cargo build --release
```

2. **Install the binary:**
```bash
mkdir -p ~/.local/share/cosmic/applets/
cp target/release/cosmic-ext-applet-ups-status ~/.local/share/cosmic/applets/
```

3. **Create the desktop file** (required for COSMIC to discover the applet):
```bash
mkdir -p ~/.local/share/applications/
cat > ~/.local/share/applications/com.owljet.CosmicAppletUpsStatus.desktop << 'EOF'
[Desktop Entry]
Name=UPS Status
Comment=Monitor UPS status using pwrstat
Type=Application
Exec=/home/YOUR_USERNAME/.local/share/cosmic/applets/cosmic-ext-applet-ups-status
Terminal=false
Categories=COSMIC;
Keywords=COSMIC;Iced;UPS;Battery;Power;
Icon=battery-symbolic
StartupNotify=true
NoDisplay=true
X-CosmicApplet=true
X-CosmicShrinkable=true
X-CosmicHoverPopup=Start
EOF

# Replace YOUR_USERNAME with your actual username
sed -i "s/YOUR_USERNAME/$USER/g" ~/.local/share/applications/com.owljet.CosmicAppletUpsStatus.desktop
```

4. **Update the desktop database:**
```bash
update-desktop-database ~/.local/share/applications/
```

5. **Restart the COSMIC panel:**
```bash
killall cosmic-panel
cosmic-panel &
```

6. **Add the applet to your panel:**
   - Right-click on the COSMIC panel
   - Select "Panel Settings" or "Configure Panel"
   - Click "Applets" → "Add Applet"
   - Find "UPS Status" in the list
   - Click it to add to your panel

## Configuration

The applet can be configured through its popup interface:

- **Panel Icon**: Choose from 🔋, ⚡, 🔌, 🪫, 🔆
- **Display Field**: Click any UPS field in the popup to display it in the panel
- **Refresh Interval**: 5s, 10s, 30s, 1m, or 2m

Configuration is stored in COSMIC's config system and persists across sessions.

## Usage

1. Add the applet to your COSMIC panel
2. Click the applet icon to view detailed UPS information
3. Click any field in the popup to set it as the panel display value
4. Click the refresh button to manually update UPS status
5. Customize the icon and refresh interval in the settings section

## Supported UPS Fields

The applet parses and displays all fields from `pwrstat -status`, including:

- Model Name
- State (Normal, On Battery, etc.)
- Battery Capacity
- Remaining Runtime
- Load (Watts and Percentage)
- Utility Voltage
- Output Voltage
- And more...

## Development

Based on the structure of [cosmic-ext-applet-external-monitor-brightness](https://github.com/cosmic-utils/cosmic-ext-applet-external-monitor-brightness).

### Building

```bash
cargo build
```

### Running

```bash
cargo run
```

## License

GPL-3.0-only

## Credits

Ported from the GNOME Shell extension [ups-status@owljet.com](https://github.com/owljet/ups-details).
