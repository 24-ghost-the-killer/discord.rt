#!/bin/bash
# Builds the example bot and starts it with the token from .env. Ctrl-C stops it.
exec "$(dirname "$0")/../run.sh" bot
