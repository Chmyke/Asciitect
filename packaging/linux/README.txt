Asciitect for Linux - ASCII art editor

Draw and animate ASCII art. Your drawings are plain text files (.asciitect).

What you need
  - A 64-bit PC: x86-64 (the x86_64 archive) or ARM64 (the arm64 archive).
  - glibc 2.31 or newer: Debian 11, Ubuntu 20.04 and every later release.
  - A Wayland or X11 desktop with OpenGL 3 or OpenGL ES 3.
  - The Open and Save windows go through the xdg-desktop-portal service, or through
    zenity when there is no portal.

Install (current user only, no root)
  tar -xzf asciitect-<version>-linux-<arch>.tar.gz
  cd asciitect-<version>-linux-<arch>
  sh install.sh

  This puts the program in ~/.local/bin, an Asciitect entry in your applications menu, the
  Asciitect icon, and the .asciitect file type, so a double-click on a drawing opens it.
  Nothing is written outside your home folder.

Start
  Pick Asciitect in the applications menu, or run ~/.local/bin/asciitect
  (just "asciitect" if ~/.local/bin is in your PATH). To open a drawing:
  asciitect drawing.asciitect

Remove
  sh uninstall.sh
  The program, the menu entry, the icons and the file type are removed. Your drawings are
  yours and stay where you saved them.

Where Asciitect keeps its own data
  ${XDG_DATA_HOME:-~/.local/share}/asciitect, that is ~/.local/share/asciitect unless you
  set XDG_DATA_HOME. It holds Asciitect's settings, your font library and the backup copies
  of the drawing you are working on. uninstall.sh keeps this folder: delete it to remove it.

License and third-party notices: LICENSE.txt and THIRD-PARTY-NOTICES.txt.
