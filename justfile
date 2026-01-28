default:
  just --list

watch-islands:
  #!/usr/bin/env sh
  cd modules/islands
  cargo leptos watch 

watch-regular:
  #!/usr/bin/env sh
  cd modules/regular
  cargo leptos watch 

clean:
  cargo clean

fmt:
  #/usr/bin/sh
  cargo fmt
  leptosfmt modules/islands
  leptosfmt modules/regular

