# Installation Instructions

## System Dependencies

Before building, you need to install the required system libraries:

### Ubuntu/Debian

```bash
sudo apt install \
    libxkbcommon-dev \
    libwayland-dev \
    libdbus-1-dev \
    pkg-config
```

### Fedora

```bash
sudo dnf install \
    libxkbcommon-devel \
    wayland-devel \
    dbus-devel \
    pkg-config
```

### Arch Linux

```bash
sudo pacman -S \
    libxkbcommon \
    wayland \
    dbus \
    pkg-config
```

## Building

Once dependencies are installed:

```bash
cargo build --release
```

## Installing

### 1. Install the Binary

```bash
# Create applet directory if it doesn't exist
mkdir -p ~/.local/share/cosmic/applets/

# Copy the built applet
cp target/release/cosmic-ext-applet-ups-status ~/.local/share/cosmic/applets/
```

### 2. Create Desktop File (REQUIRED)

COSMIC applets require a `.desktop` file to be discovered by the system:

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

# Update desktop database
update-desktop-database ~/.local/share/applications/
```

### 3. Restart COSMIC Panel

```bash
killall cosmic-panel
cosmic-panel &
```

### 4. Add to Panel

- Right-click on the COSMIC panel
- Select "Panel Settings" or "Configure Panel"
- Click "Applets" → "Add Applet"
- Find "UPS Status" in the list
- Click it to add to your panel

## pwrstat Setup

### Installing pwrstat

Download and install pwrstat from CyberPower's website:
https://www.cyberpowersystems.com/products/software/power-panel-personal/

### Configuring sudo access

To allow the applet to run pwrstat without password prompts:

```bash
sudo visudo -f /etc/sudoers.d/pwrstat
```

Add this line (replace `USERNAME` with your username):

```
USERNAME ALL=(ALL) NOPASSWD: /usr/sbin/pwrstat
```

Or if pwrstat is in a different location, find it with:

```bash
which pwrstat
```

Then use that path in the sudoers file.

### Testing

Test that pwrstat works:

```bash
sudo pwrstat -status
```

You should see output similar to:

```
The UPS information shows as following:

        Properties:
                Model Name................... CP1500PFCLCD
                Firmware Number.............. CRDA103-402Lx.D
                Rating Voltage............... 120 V
                Rating Power................. 900 Watt

        Current UPS status:
                State........................ Normal
                Power Supply by.............. Utility Power
                Utility Voltage.............. 120 V
                Output Voltage............... 120 V
                Battery Capacity............. 100 %
                Remaining Runtime............ 65 min.
                Load......................... 126 Watt(14 %)
                Line Interaction............. None
                Test Result.................. Unknown
                Last Power Event............. None
```

If this works, the applet should work too!
