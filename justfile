default:
  just --list

watch-islands:
  #/usr/bin/sh
  cd modules/islands
  cargo leptos watch

clean:
  cargo clean


fmt:
  #/usr/bin/sh
  cargo fmt
  leptosfmt modules/islands


