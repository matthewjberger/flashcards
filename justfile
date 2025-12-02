default:
    @just --list

serve:
    npx tailwindcss -i ./input.css -o ./public/styles.css
    trunk serve

tailwind-watch:
    npx tailwindcss -i ./input.css -o ./public/styles.css --watch

build:
    npx tailwindcss -i ./input.css -o ./public/styles.css --minify
    trunk build --release

fmt:
    cargo fmt

lint:
    cargo clippy -- -D warnings
