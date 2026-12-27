# ADR-01: Núcleo em Rust com UI egui

Status: aceito (27/12/2026)

## Contexto
A suíte deve ser local-first, sem Electron, com um só código para desktop e WebAssembly.

## Decisão
Núcleo em Rust e interface egui, herdados da família Craft (WordCraft, GridCraft, DeckCraft, PdfCraft).

## Consequências
Os upstreams estão em alpha. Exigem Rust 1.95 (visto no WordCraft e no PdfCraft) e edição 2024.
