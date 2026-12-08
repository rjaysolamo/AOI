#![forbid(unsafe_code)]

use aoi_ui_kit::{color_to_rgba, palette, ThemeVariant};
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let palette = palette(ThemeVariant::Dark);
    let background = color_to_rgba(palette.background);
    let surface = color_to_rgba(palette.surface);
    let foreground = color_to_rgba(palette.foreground);
    let muted = color_to_rgba(palette.muted);
    let border = color_to_rgba(palette.border);
    let primary = color_to_rgba(palette.primary);

    rsx! {
        main {
            style: "min-height:100vh;background:{background};color:{foreground};font-family:Inter,ui-sans-serif,system-ui,sans-serif;padding:32px;",
            div {
                style: "max-width:1120px;margin:0 auto;",
                header {
                    style: "display:flex;align-items:center;justify-content:space-between;gap:16px;margin-bottom:48px;",
                    div {
                        h1 { style: "font-size:28px;letter-spacing:0.16em;margin:0;", "AOI" }
                        p { style: "color:{muted};font-size:12px;letter-spacing:0.18em;margin:8px 0 0;", "AUTONOMOUS ONCHAIN INTELLIGENCE" }
                    }
                    span {
                        style: "border:1px solid {border};border-radius:999px;padding:8px 12px;color:{muted};font-size:12px;",
                        "SOLANA · PAPER MODE"
                    }
                }
                section {
                    style: "margin-bottom:36px;",
                    p { style: "color:{primary};font-size:12px;letter-spacing:0.2em;text-transform:uppercase;", "Intelligence workspace" }
                    h2 { style: "font-size:clamp(32px,6vw,56px);line-height:1.05;max-width:760px;margin:12px 0;", "See the signal. Trace the network." }
                    p { style: "max-width:680px;color:{muted};font-size:16px;line-height:1.7;", "Discover emerging assets, inspect public wallet activity, and evaluate onchain risk. AOI is in its foundation phase; live trading is disabled." }
                }
                section {
                    style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:16px;",
                    MetricCard { title: "Token discovery", detail: "Solana launch and liquidity monitoring", state: "PLANNED", surface: surface.clone(), border: border.clone(), muted: muted.clone() }
                    MetricCard { title: "Wallet intelligence", detail: "Holder analysis and public wallet activity", state: "PLANNED", surface: surface.clone(), border: border.clone(), muted: muted.clone() }
                    MetricCard { title: "Risk analysis", detail: "Evidence-backed risk indicators", state: "PLANNED", surface: surface.clone(), border: border.clone(), muted: muted.clone() }
                    MetricCard { title: "Paper trading", detail: "Simulated execution only", state: "INITIAL MODE", surface: surface.clone(), border: border.clone(), muted: muted.clone() }
                }
                footer {
                    style: "margin-top:48px;padding-top:20px;border-top:1px solid {border};color:{muted};font-size:12px;",
                    "AOI · Rust-first · Dioxus + KATANG · No private keys required"
                }
            }
        }
    }
}

#[component]
fn MetricCard(
    title: &'static str,
    detail: &'static str,
    state: &'static str,
    surface: String,
    border: String,
    muted: String,
) -> Element {
    rsx! {
        article {
            style: "background:{surface};border:1px solid {border};border-radius:16px;padding:22px;min-height:132px;",
            p { style: "color:{muted};font-size:11px;letter-spacing:0.14em;margin:0 0 16px;", "{state}" }
            h3 { style: "font-size:18px;margin:0 0 8px;", "{title}" }
            p { style: "color:{muted};font-size:13px;line-height:1.5;margin:0;", "{detail}" }
        }
    }
}
