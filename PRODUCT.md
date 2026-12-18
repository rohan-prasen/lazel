# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

Astro with static output and the existing public logo assets.

## Users

Developers coordinating builds, tests and linting across languages in a single repository.

## Product Purpose

Lazel runs the shell commands a team already uses in dependency order. One root `lazel.toml` connects projects without requiring a shared language or package manager.

## Operating Context

Developers invoke the Rust CLI from their workspace on macOS, Linux or Windows. Unix tasks use /bin/sh and Windows tasks use cmd.exe.

## Capabilities and Constraints

The default is one job. Independent tasks can run concurrently with an explicit limit. Local caching is opt-in and requires declared inputs. The installers support x86-64 and ARM64.

## Brand Commitments

Lazel means lazy + Bazel. The supplied light and dark marks show a four-point star inside a diamond with four nodes.

## Evidence on Hand

README.md contains the installation commands. The Rust generator and Python app in examples/mixed-language demonstrate ordering and local cache restores. The repository includes MIT and Apache 2.0 licenses.
