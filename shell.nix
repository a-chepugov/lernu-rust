# shell.nix
{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = [
    pkgs.rustup        # менеджер версий Rust
    pkgs.cargo         # менеджер пакетов Rust (может быть включён через rustup)
  ];

  shellHook = ''
    # Инициализация rustup, если нужно
    export CARGO_HOME=$HOME/.cargo
    export RUSTUP_HOME=$HOME/.rustup

    export RUST_BACKTRACE=always
    export CARGO_TERM_COLOR=always

    rustup default stable
  '';
}
