//! Leptos server-rendered interface for the wellness-only package.

use leptos::prelude::*;
use wildfire_wellness_core::{
    NO_CLAIM_STATEMENT, PRODUCT_LABEL, PRODUCT_NAME, PRODUCT_RELEASE_LABEL,
};

/// Renders the general-wellness dashboard.
#[component]
pub fn App() -> impl IntoView {
    view! {
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta name="description" content="Open-source general wellness software." />
                <title>{format!("{PRODUCT_NAME} | {PRODUCT_LABEL}")}</title>
                <link rel="stylesheet" href="/assets/styles.css" />
            </head>
            <body>
                <a class="skip-link" href="#content">"Skip to content"</a>
                <header class="site-header">
                    <div class="brand">
                        <p class="eyebrow">{PRODUCT_RELEASE_LABEL}</p>
                        <h1>{PRODUCT_NAME}</h1>
                    </div>
                    <span class="working-name">"Working name — public release pending review"</span>
                </header>
                <main id="content" class="layout">
                    <section class="notice" aria-labelledby="package-statement">
                        <h2 id="package-statement">"Package statement"</h2>
                        <p>{NO_CLAIM_STATEMENT}</p>
                    </section>

                    <section class="hero" aria-labelledby="welcome-title">
                        <div>
                            <p class="eyebrow">"Local by default"</p>
                            <h2 id="welcome-title">"Your space for small, user-led reflections."</h2>
                            <p>
                                "Keep notes, choose a routine, and view descriptive data you choose to import. "
                                "The package does not interpret the information for you."
                            </p>
                        </div>
                        <a class="button" href="#check-in">"Start a check-in"</a>
                    </section>

                    <section class="education-panel" aria-labelledby="information-title">
                        <p class="eyebrow">"General information"</p>
                        <h2 id="information-title">"How the package handles your records"</h2>
                        <ul>
                            <li>"Choose what you want to write, import, export, or remove."</li>
                            <li>"Imported values remain descriptive; the package does not interpret them."</li>
                            <li>"The default setup keeps records in the local configured data store."</li>
                        </ul>
                    </section>

                    <div class="card-grid">
                        <section class="card" id="check-in" aria-labelledby="check-in-title">
                            <h2 id="check-in-title">"Check-in"</h2>
                            <p>"Save a short, user-defined reflection."</p>
                            <form action="/api/check-ins" method="post">
                                <label for="check-in-label">"Label"</label>
                                <input id="check-in-label" name="label" maxlength="120" required />
                                <label for="check-in-note">"Note (optional)"</label>
                                <textarea id="check-in-note" name="note" maxlength="2000"></textarea>
                                <button type="submit">"Save check-in"</button>
                            </form>
                        </section>

                        <section class="card" aria-labelledby="journal-title">
                            <h2 id="journal-title">"Journal"</h2>
                            <p>"Keep a private note in your chosen words."</p>
                            <form action="/api/journal" method="post">
                                <label for="journal-entry">"Entry"</label>
                                <textarea id="journal-entry" name="entry" maxlength="8000" required></textarea>
                                <button type="submit">"Save entry"</button>
                            </form>
                        </section>

                        <section class="card" aria-labelledby="goal-title">
                            <h2 id="goal-title">"Routine or goal"</h2>
                            <p>"Set a simple intention that belongs to you."</p>
                            <form action="/api/goals" method="post">
                                <label for="goal-value">"Title"</label>
                                <input id="goal-value" name="title" maxlength="240" required />
                                <button type="submit">"Save item"</button>
                            </form>
                        </section>
                    </div>

                    <section class="source-panel" aria-labelledby="source-title">
                        <div>
                            <p class="eyebrow">"Read-only sources"</p>
                            <h2 id="source-title">"Import descriptive readings"</h2>
                            <p>
                                "Compatible sources may send a timestamp, value, unit, and user label. "
                                "They cannot receive commands or settings from this package."
                            </p>
                        </div>
                        <div class="source-actions">
                            <a class="button button-secondary" href="/api/readings">"View imported readings"</a>
                            <a class="button button-secondary" href="/api/trends">"View descriptive trends"</a>
                            <a class="text-link" href="/api/export">"Export local data"</a>
                        </div>
                    </section>

                    <section class="data-panel" aria-labelledby="data-title">
                        <h2 id="data-title">"Your data"</h2>
                        <p>"Export your local records or remove them when you choose."</p>
                        <form action="/api/data" method="post">
                            <input type="hidden" name="_method" value="delete" />
                            <button class="danger" type="submit">"Remove local data"</button>
                        </form>
                    </section>
                </main>
                <footer class="site-footer">
                    <p>{NO_CLAIM_STATEMENT}</p>
                    <p>"See NOTICE and PRODUCT_BOUNDARY.md before distributing a modified package."</p>
                </footer>
            </body>
        </html>
    }
}
