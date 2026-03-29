use maud::{html, PreEscaped};

pub struct LandingPage;

impl LandingPage {
    pub fn render(user_email: Option<&str>, _is_auth_disabled: bool) -> String {
        html! {
            html lang="en" {
                head {
                    meta charset="utf-8" {}
                    meta name="viewport" content="width=device-width, initial-scale=1" {}
                    title { "Welcome - CRUD Creator" }
                    link rel="stylesheet" href="/assets/styles.css" {}
                    script src="https://cdn.tailwindcss.com" {}
                }
                body class="bg-slate-950 text-white min-h-screen antialiased" {
                    // Gradient overlay
                    div class="fixed inset-0 bg-gradient-to-br from-orange-950/40 via-slate-950 to-red-950/20 pointer-events-none" {}

                    div class="relative z-10" {
                        // Nav
                        nav class="flex items-center justify-between px-8 py-6 max-w-7xl mx-auto" {
                            div class="flex items-center gap-2" {
                                div class="w-8 h-8 bg-gradient-to-br from-orange-500 to-red-600 rounded-lg" {}
                                span class="text-lg font-semibold tracking-tight" { "crud-creator" }
                            }
                            div class="flex items-center gap-4" {
                                a href="/health" class="text-sm text-slate-400 hover:text-white transition-colors" { "Health" }
                                @if let Some(email) = user_email {
                                    span class="text-sm text-slate-400" { (email) }
                                    a href="/auth/logout" class="text-sm px-4 py-2 bg-white/10 hover:bg-white/20 rounded-lg transition-colors" { "Sign Out" }
                                } @else {
                                    a href="/auth/login" class="text-sm px-4 py-2 bg-white/10 hover:bg-white/20 rounded-lg transition-colors" { "Sign In" }
                                }
                            }
                        }

                        // Hero
                        main class="max-w-5xl mx-auto px-8 pt-24 pb-16" {
                            div class="text-center" {
                                div class="inline-flex items-center gap-2 px-3 py-1 bg-orange-500/10 border border-orange-500/20 rounded-full text-orange-400 text-sm mb-8" {
                                    (PreEscaped(r#"<svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M13 10V3L4 14h7v7l9-11h-7z"/></svg>"#))
                                    "Rust · Axum · Turso"
                                }

                                h1 class="text-6xl font-bold tracking-tight mb-6 bg-gradient-to-r from-white via-orange-100 to-red-200 bg-clip-text text-transparent leading-tight" {
                                    "Build full-stack apps" br {} "at lightning speed"
                                }

                                p class="text-xl text-slate-400 max-w-2xl mx-auto mb-12 leading-relaxed" {
                                    "A production-ready starter template with authentication, graph database, serverless deployment, and everything you need to ship fast."
                                }

                                div class="flex items-center justify-center gap-4" {
                                    a href="/items" class="inline-flex items-center gap-2 px-6 py-3 bg-orange-600 hover:bg-orange-500 text-white font-medium rounded-xl transition-all hover:shadow-lg hover:shadow-orange-500/25" {
                                        (PreEscaped(r#"<svg class="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M4 6h16M4 10h16M4 14h16M4 18h16"/></svg>"#))
                                        "Go to Dashboard"
                                    }
                                    a href="https://github.com/luiscarlosjayk/crud-creator" target="_blank" class="inline-flex items-center gap-2 px-6 py-3 bg-white/5 hover:bg-white/10 border border-white/10 text-white font-medium rounded-xl transition-all" {
                                        "View Source"
                                        (PreEscaped(r#"<svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14"/></svg>"#))
                                    }
                                }
                            }

                            // Feature cards
                            div class="grid grid-cols-1 md:grid-cols-3 gap-6 mt-24" {
                                // Auth card
                                div class="group p-6 bg-white/[0.03] border border-white/[0.06] rounded-2xl hover:bg-white/[0.06] transition-all" {
                                    div class="w-10 h-10 bg-orange-500/10 rounded-xl flex items-center justify-center mb-4" {
                                        (PreEscaped(r#"<svg class="w-5 h-5 text-orange-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z"/></svg>"#))
                                    }
                                    h3 class="text-lg font-semibold mb-2" { "AWS Cognito Auth" }
                                    p class="text-sm text-slate-400 leading-relaxed" {
                                        "OAuth2 authorization code flow, JWT validation, HTTP-only cookies, token refresh, and multi-tenant organizations via Cognito Groups."
                                    }
                                }

                                // DB card
                                div class="group p-6 bg-white/[0.03] border border-white/[0.06] rounded-2xl hover:bg-white/[0.06] transition-all" {
                                    div class="w-10 h-10 bg-emerald-500/10 rounded-xl flex items-center justify-center mb-4" {
                                        (PreEscaped(r#"<svg class="w-5 h-5 text-emerald-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M4 7v10c0 2.21 3.582 4 8 4s8-1.79 8-4V7M4 7c0 2.21 3.582 4 8 4s8-1.79 8-4M4 7c0-2.21 3.582-4 8-4s8 1.79 8 4"/></svg>"#))
                                    }
                                    h3 class="text-lg font-semibold mb-2" { "Graph Database" }
                                    p class="text-sm text-slate-400 leading-relaxed" {
                                        "SimpleGraph pattern on SQLite via Turso. Nodes and edges with JSONB bodies. Flexible schema, powerful traversals, zero config."
                                    }
                                }

                                // Deploy card
                                div class="group p-6 bg-white/[0.03] border border-white/[0.06] rounded-2xl hover:bg-white/[0.06] transition-all" {
                                    div class="w-10 h-10 bg-red-500/10 rounded-xl flex items-center justify-center mb-4" {
                                        (PreEscaped(r#"<svg class="w-5 h-5 text-red-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2"><path stroke-linecap="round" stroke-linejoin="round" d="M3 15a4 4 0 004 4h9a5 5 0 10-.1-9.999 5.002 5.002 0 10-9.78 2.096A4.001 4.001 0 003 15z"/></svg>"#))
                                    }
                                    h3 class="text-lg font-semibold mb-2" { "Serverless Deploy" }
                                    p class="text-sm text-slate-400 leading-relaxed" {
                                        "AWS Lambda with CDK infrastructure as code. CloudFront CDN, custom domains, and Lambda Web Adapter for Axum."
                                    }
                                }
                            }

                            // Tech stack
                            div class="mt-20 text-center" {
                                p class="text-xs uppercase tracking-widest text-slate-500 mb-6" { "Built with" }
                                div class="flex items-center justify-center gap-6 flex-wrap" {
                                    @for tech in &["Axum", "Rust", "Maud", "Turso", "AWS CDK", "Cognito", "TailwindCSS"] {
                                        span class="px-3 py-1.5 text-sm text-slate-400 bg-white/[0.03] border border-white/[0.06] rounded-lg" {
                                            (*tech)
                                        }
                                    }
                                }
                            }
                        }

                        // Footer
                        footer class="max-w-5xl mx-auto px-8 py-8 border-t border-white/[0.06]" {
                            p class="text-center text-sm text-slate-600" {
                                (PreEscaped("crud-creator &middot; Rust flavor &middot; MIT License"))
                            }
                        }
                    }
                }
            }
        }.into_string()
    }
}
