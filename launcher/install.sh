#!/bin/sh
# Put Kubushka among the programs of this desktop (Linux): ./install.sh
# It writes one file - ~/.local/share/applications/kubushka.desktop - that starts the
# launcher from where it lies now; nothing is copied. ./install.sh --remove takes
# the file away again.
set -e
here="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
if [ "$1" = "--remove" ]; then
  rm -f "$apps/kubushka.desktop"
  echo "removed $apps/kubushka.desktop"
  exit 0
fi
mkdir -p "$apps"
# (an entry from the time when the program was called Alea, if it led here, leads nowhere now)
if [ -f "$apps/alea.desktop" ] && grep -q "$here/alea" "$apps/alea.desktop"; then rm -f "$apps/alea.desktop"; fi
cat > "$apps/kubushka.desktop" <<END
[Desktop Entry]
Type=Application
Name=Kubushka
GenericName=Notebooks
Comment=Notebooks on a die
Exec="$here/kubushka" %F
Icon=$here/icon.png
Terminal=false
Categories=Office;Utility;
MimeType=text/html;
StartupWMClass=kubushka
END
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$apps" >/dev/null 2>&1 || true
echo "written: $apps/kubushka.desktop"
