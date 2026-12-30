#!/bin/sh
# xtask-commit-msg-hook
# Installed by `cargo xtask install-hooks`, which replaces this file. `git commit --no-verify`
# skips it.
path=$1
case $path in
/* | [A-Za-z]:*) ;;
*) path=$PWD/$path ;;
esac
exec cargo xtask check-commits --message-file "$path"
