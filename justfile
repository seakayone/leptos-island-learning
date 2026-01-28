default:
  just --list

watch-islands:
  #/usr/bin/sh
  cd modules/islands
  cargo leptos watch
