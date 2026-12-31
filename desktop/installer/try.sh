#!/bin/bash
# Installs Quantika desktop from $1 as its user would, starts it, waits until its page answers, and
# keeps a picture of the screen in $2. For GitHub's machines: what it installs stays.
set -euo pipefail
installer=$1 picture=$2
case $(uname) in
Linux)
	kept=${XDG_CONFIG_HOME:-$HOME/.config}/quantika
	Xvfb :99 -screen 0 1440x900x24 &
	export DISPLAY=:99
	chmod +x "$installer"
	"$installer" --version
	"$installer" &
	shot() { import -window root "$picture"; }
	;;
Darwin)
	kept="$HOME/Library/Application Support/Quantika"
	hdiutil attach -nobrowse -mountpoint /tmp/quantika-installer "$installer"
	cp -R /tmp/quantika-installer/Quantika.app /Applications/
	hdiutil detach /tmp/quantika-installer
	codesign --verify --deep --strict --verbose=2 /Applications/Quantika.app
	open /Applications/Quantika.app
	shot() { screencapture -x "$picture"; }
	;;
*)
	kept=$APPDATA/Quantika
	picture=$(cygpath -wa "$picture")
	# In PowerShell, as Git's shell takes /S for a folder.
	powershell -NoProfile -Command "Start-Process -Wait '$(cygpath -wa "$installer")' /S"
	"$LOCALAPPDATA/Quantika/quantika.exe" &
	shot() {
		powershell -NoProfile -Command "
			Add-Type -AssemblyName System.Windows.Forms, System.Drawing
			\$all = [System.Windows.Forms.SystemInformation]::VirtualScreen
			\$shot = New-Object System.Drawing.Bitmap \$all.Width, \$all.Height
			[System.Drawing.Graphics]::FromImage(\$shot).CopyFromScreen(\$all.Location, [System.Drawing.Point]::Empty, \$all.Size)
			\$shot.Save('$picture')"
	}
	;;
esac

# The engine keeps what's shown as soon as the page says it's ready.
for _ in $(seq 60); do
	if [ -s "$kept/glass/screen.json" ]; then
		sleep 12 # For its prices.
		shot
		echo "Quantika opened"
		exit 0
	fi
	sleep 2
done
shot || true
echo "Quantika's page didn't answer in two minutes" >&2
exit 1
