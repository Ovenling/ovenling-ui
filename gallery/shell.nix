{ pkgs ? import <nixpkgs> { } }:
pkgs.mkShell {
  packages = with pkgs; [ cargo rustc pkg-config ];
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [
    libglvnd
    libxkbcommon
    wayland
    libx11
    libxcursor
    libxi
    libxrandr
  ]);
}
