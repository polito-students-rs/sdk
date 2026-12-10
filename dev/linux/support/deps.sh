#!/usr/bin/env bash

set -euo pipefail

nvm_version="v0.40.5"
export NVM_DIR="${NVM_DIR:-$HOME/.nvm}"

if [ ! -s "$NVM_DIR/nvm.sh" ]; then
  curl -fsSL "https://raw.githubusercontent.com/nvm-sh/nvm/$nvm_version/install.sh" | bash
fi

\. "$NVM_DIR/nvm.sh"

nvm install 24
nvm use 24

npm install @openapitools/openapi-generator-cli -D

# openapi-generator-cli runs the generator jar with java
if ! command -v java >/dev/null 2>&1; then
  if command -v apt-get >/dev/null 2>&1; then
    sudo apt-get install -y openjdk-21-jre-headless
  elif command -v dnf >/dev/null 2>&1; then
    sudo dnf install -y java-21-openjdk-headless
  elif command -v pacman >/dev/null 2>&1; then
    sudo pacman -S --needed --noconfirm jre21-openjdk-headless
  elif command -v zypper >/dev/null 2>&1; then
    sudo zypper install -y java-21-openjdk-headless
  elif command -v brew >/dev/null 2>&1; then
    brew install openjdk@21
    echo "openjdk@21 is keg-only: add $(brew --prefix openjdk@21)/bin to PATH" >&2
  else
    echo "no supported package manager found: install Java 21 manually" >&2
    exit 1
  fi
fi

# act command
curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/nektos/act/master/install.sh | bash