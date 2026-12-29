use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="description" content="Portfolio of Jay Kumar Patil, a platform/software engineer building reliable, human-friendly distributed systems and developer tooling.">
<meta name="robots" content="index, follow">
<meta name="author" content="Jay Kumar Patil">
<link rel="canonical" href="https://example.com/">
<meta property="og:type" content="website">
<meta property="og:title" content="Jay Kumar Patil — Portfolio">
<meta property="og:description" content="Platform / Software Engineer — building reliable, human-friendly systems.">
<meta property="og:url" content="https://example.com/">
<meta property="og:site_name" content="Jay Kumar Patil — Portfolio">
<meta property="og:image" content="https://example.com/og-image.png">
<meta property="og:image:alt" content="Portrait of Jay Kumar Patil">
<meta property="og:locale" content="en_US">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="Jay Kumar Patil — Portfolio">
<meta name="twitter:description" content="Platform / Software Engineer — building reliable, human-friendly systems.">
<meta name="twitter:image" content="https://example.com/og-image.png">
<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "Person",
  "name": "Jay Kumar Patil",
  "url": "https://example.com/",
  "jobTitle": "Platform / Software Engineer",
  "description": "Designs and builds distributed systems and developer tooling, with a focus on accessibility, performance, and clean architecture.",
  "sameAs": ["https://github.com/example"],
  "email": "mailto:jay@example.com",
  "knowsAbout": ["Rust", "Go", "Kubernetes", "PostgreSQL", "gRPC", "Observability"]
}
</script>
<script>
(function () {
  try {
    var t = localStorage.getItem("theme");
    if (t === "dark" || t === "light") {
      document.documentElement.setAttribute("data-theme", t);
    }
  } catch (e) { /* storage unavailable: fall back to system preference */ }
})();
</script>
<title>Jay Kumar Patil — Portfolio</title>
<style>
  :root {
    --bg: #ffffff;
    --fg: #1a1a2e;
    --accent: #0b6e4f;
    --muted: #55556b;
    --card: #f4f4f8;
  }
  @media (prefers-color-scheme: dark) {
    :root {
      --bg: #12121a;
      --fg: #f0f0f5;
      --accent: #4ade80;
      --muted: #a0a0b8;
      --card: #1e1e2c;
    }
  }
  :root[data-theme="light"] {
    --bg: #ffffff;
    --fg: #1a1a2e;
    --accent: #0b6e4f;
    --muted: #55556b;
    --card: #f4f4f8;
  }
  :root[data-theme="dark"] {
    --bg: #12121a;
    --fg: #f0f0f5;
    --accent: #4ade80;
    --muted: #a0a0b8;
    --card: #1e1e2c;
  }
  #theme-toggle {
    margin-top: 0.75rem;
    background: var(--card);
    color: var(--fg);
    border: 1px solid var(--accent);
    border-radius: 999px;
    padding: 0.35rem 1rem;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  #theme-toggle:hover { background: var(--accent); color: var(--bg); }
  * { box-sizing: border-box; }
  body {
    margin: 0;
    font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
    background: var(--bg);
    color: var(--fg);
    line-height: 1.6;
  }
  a.skip-link {
    position: absolute;
    left: -999px;
    top: 0;
    background: var(--accent);
    color: var(--bg);
    padding: 0.5rem 1rem;
    z-index: 10;
  }
  a.skip-link:focus { left: 0; }
  header, main, footer { max-width: 60rem; margin: 0 auto; padding: 1.5rem; }
  header { border-bottom: 2px solid var(--accent); }
  h1 { font-size: 2rem; margin: 0 0 0.25rem; }
  p.tagline { color: var(--muted); margin: 0; }
  nav ul {
    list-style: none;
    margin: 0.75rem 0 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 1.25rem;
  }
  nav a { text-decoration: none; font-weight: 600; }
  nav a:hover { text-decoration: underline; }
  section { margin: 2rem 0; }
  .grid {
    display: grid;
    gap: 0.75rem;
    grid-template-columns: 1fr;
  }
  @media (min-width: 40rem) {
    .grid { grid-template-columns: repeat(2, 1fr); }
  }
  .card {
    background: var(--card);
    border-radius: 0.5rem;
    padding: 1rem 1.25rem;
    margin: 0;
  }
  .card h3 { margin-top: 0; }
  .timeline {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }
  .timeline .card { display: flex; flex-direction: column; gap: 0.25rem; }
  .timeline .role { color: var(--muted); font-size: 0.9rem; margin: 0; }
  ul.chips {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  ul.chips li {
    background: var(--card);
    border: 1px solid var(--accent);
    border-radius: 999px;
    padding: 0.25rem 0.75rem;
    font-size: 0.9rem;
  }
  address { font-style: normal; }
  a { color: var(--accent); }
  a:focus-visible, button:focus-visible {
    outline: 3px solid var(--accent);
    outline-offset: 2px;
  }
  footer { border-top: 1px solid var(--muted); font-size: 0.9rem; color: var(--muted); }
</style>
</head>
<body>
<a class="skip-link" href="#main-content" aria-label="Skip to main content">Skip to main content</a>
<header role="banner">
  <h1>Jay Kumar Patil</h1>
  <p class="tagline">Platform / Software Engineer — building reliable, human-friendly systems.</p>
  <nav aria-label="Portfolio sections">
    <ul>
      <li><a href="#about">About</a></li>
      <li><a href="#projects">Projects</a></li>
      <li><a href="#experience">Experience</a></li>
      <li><a href="#skills">Skills</a></li>
      <li><a href="#contact">Contact</a></li>
    </ul>
  </nav>
  <button id="theme-toggle" type="button" aria-pressed="false" aria-label="Toggle dark theme">Dark theme</button>
</header>
<main id="main-content" role="main">
  <section id="about" aria-labelledby="about-heading">
    <h2 id="about-heading">About</h2>
    <p>I design and build distributed systems and developer tooling, with a focus on
       accessibility, performance, and clean architecture.</p>
  </section>
  <section id="projects" aria-labelledby="projects-heading">
    <h2 id="projects-heading">Projects</h2>
    <div class="grid">
      <article class="card">
        <h3>Rust std HTTP portfolio server</h3>
        <p>A zero-dependency Rust web server serving semantic, accessible HTML.</p>
      </article>
      <article class="card">
        <h3>Kubernetes deployment pipeline</h3>
        <p>Declarative dev/stage/prod environments with automated gates.</p>
      </article>
    </div>
  </section>
  <section id="experience" aria-labelledby="experience-heading">
    <h2 id="experience-heading">Experience</h2>
    <div class="timeline" role="list" aria-label="Work experience timeline">
      <article class="card" role="listitem">
        <h3>Platform Engineer</h3>
        <p class="role">2023 — present</p>
        <p>Building developer platforms, CI/CD automation, and observability tooling.</p>
      </article>
      <article class="card" role="listitem">
        <h3>Software Engineer</h3>
        <p class="role">2020 — 2023</p>
        <p>Designed and operated distributed backend services with strict SLOs.</p>
      </article>
    </div>
  </section>
  <section id="skills" aria-labelledby="skills-heading">
    <h2 id="skills-heading">Skills</h2>
    <ul class="chips" aria-label="Technical skills">
      <li>Rust</li>
      <li>Go</li>
      <li>Kubernetes</li>
      <li>PostgreSQL</li>
      <li>gRPC</li>
      <li>Observability</li>
    </ul>
  </section>
  <section id="contact" aria-labelledby="contact-heading">
    <h2 id="contact-heading">Contact</h2>
    <address>
      <p>Email: <a href="mailto:jay@example.com">jay@example.com</a></p>
      <p>GitHub: <a href="https://github.com/example" rel="me">github.com/example</a></p>
    </address>
  </section>
</main>
<footer role="contentinfo">
  <p>&copy; 2026 Jay Kumar Patil — served from a zero-dependency Rust binary.</p>
</footer>
<script>
(function () {
  var root = document.documentElement;
  var btn = document.getElementById("theme-toggle");
  if (!btn) return;
  function effectiveTheme() {
    var t = root.getAttribute("data-theme");
    if (t === "dark" || t === "light") return t;
    return window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches
      ? "dark"
      : "light";
  }
  function sync() {
    btn.setAttribute("aria-pressed", effectiveTheme() === "dark" ? "true" : "false");
  }
  btn.addEventListener("click", function () {
    var next = effectiveTheme() === "dark" ? "light" : "dark";
    root.setAttribute("data-theme", next);
    try { localStorage.setItem("theme", next); } catch (e) { /* ignore */ }
    sync();
  });
  sync();
})();
</script>
</body>
</html>
"##;

/// Parses a WCAG relative luminance for a `#rrggbb` hex color.
///
/// Implements the sRGB relative-luminance formula from the WCAG 2.x
/// contrast algorithm: each 8-bit channel is normalized to [0, 1],
/// inverse-companded with the sRGB transfer function, then combined
/// with the standard luma weights.
#[cfg(test)]
fn relative_luminance(hex: &str) -> f64 {
    let hex = hex.trim_start_matches('#');
    assert_eq!(hex.len(), 6, "expected a 6-digit hex color, got {hex:?}");
    let channel = |i: usize| {
        let v = u8::from_str_radix(&hex[i..i + 2], 16).expect("valid hex digit pair");
        let c = f64::from(v) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4)
}

/// Computes the WCAG contrast ratio between two `#rrggbb` colors.
///
/// Returns a value in the range 1.0 (identical colors) to 21.0
/// (black on white), per the WCAG 2.x definition:
/// `(L_lighter + 0.05) / (L_darker + 0.05)`.
#[cfg(test)]
fn contrast_ratio(fg: &str, bg: &str) -> f64 {
    let (l_fg, l_bg) = (relative_luminance(fg), relative_luminance(bg));
    let (lighter, darker) = if l_fg >= l_bg {
        (l_fg, l_bg)
    } else {
        (l_bg, l_fg)
    };
    (lighter + 0.05) / (darker + 0.05)
}

/// Extracts the CSS custom-property color tokens declared inside the
/// first `:root { ... }` block of the embedded page, e.g. `--bg: #ffffff`.
///
/// Returns a map of token name (without the leading `--`) to hex value.
#[cfg(test)]
fn root_color_tokens(css: &str) -> std::collections::HashMap<String, String> {
    let start = css.find(":root {").expect("page CSS missing :root block");
    let rest = &css[start..];
    let end = rest.find('}').expect("unterminated :root block");
    let block = &rest[..end];
    block
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let (name, value) = line.split_once(':')?;
            let name = name.trim().strip_prefix("--")?;
            let value = value.trim().trim_end_matches(';').trim();
            if value.starts_with('#') {
                Some((name.to_string(), value.to_string()))
            } else {
                None
            }
        })
        .collect()
}

fn response(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn handle_client(mut stream: TcpStream) {
    let peer = stream
        .peer_addr()
        .map(|a| a.to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    if let Ok(try_clone) = stream.try_clone() {
        let mut reader = BufReader::new(try_clone);
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) > 0 {
            eprintln!("[{peer}] {}", line.trim());
        }
    }
    let resp = response("200 OK", PAGE);
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn run(listener: TcpListener) -> std::io::Result<()> {
    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                thread::spawn(move || handle_client(s));
            }
            Err(e) => eprintln!("connection error: {e}"),
        }
    }
    Ok(())
}

fn main() {
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());
    let listener = TcpListener::bind(&addr).expect("failed to bind TCP listener");
    eprintln!("listening on {addr}");
    run(listener).expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn response_includes_status_and_content_length() {
        let resp = response("200 OK", "<p>hi</p>");
        assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(resp.contains("Content-Type: text/html; charset=utf-8"));
        assert!(resp.contains(&format!("Content-Length: {}", "<p>hi</p>".len())));
        assert!(resp.ends_with("\r\n\r\n<p>hi</p>"));
    }

    #[test]
    fn page_is_semantic_and_accessible() {
        for needle in [
            "<header role=\"banner\">",
            "<main id=\"main-content\" role=\"main\">",
            "<footer role=\"contentinfo\">",
            "skip-link",
            "prefers-color-scheme: dark",
            "aria-labelledby",
        ] {
            assert!(PAGE.contains(needle), "page missing {needle}");
        }
    }

    #[test]
    fn page_has_keyboard_focus_visible_states() {
        assert!(PAGE.contains("a:focus-visible, button:focus-visible"));
        assert!(PAGE.contains("outline: 3px solid var(--accent)"));
        assert!(PAGE.contains("outline-offset: 2px"));
    }

    #[test]
    fn page_has_skip_to_content_link() {
        assert!(PAGE.contains("<a class=\"skip-link\" href=\"#main-content\""));
        assert!(PAGE.contains("Skip to main content"));
        assert!(PAGE.contains("a.skip-link:focus { left: 0; }"));
    }

    #[test]
    fn page_has_aria_landmarks_and_labels() {
        for needle in [
            "role=\"banner\"",
            "role=\"main\"",
            "role=\"contentinfo\"",
            "<nav aria-label=\"Portfolio sections\">",
            "aria-label=\"Technical skills\"",
            "aria-label=\"Work experience timeline\"",
            "role=\"listitem\"",
        ] {
            assert!(PAGE.contains(needle), "page missing {needle}");
        }
    }

    #[test]
    fn page_has_all_portfolio_sections() {
        for id in ["about", "projects", "experience", "skills", "contact"] {
            assert!(
                PAGE.contains(&format!("id=\"{id}\"")),
                "page missing section #{id}"
            );
        }
    }

    #[test]
    fn page_has_accessible_navigation() {
        assert!(PAGE.contains("<nav aria-label=\"Portfolio sections\">"));
        for href in [
            "href=\"#about\"",
            "href=\"#projects\"",
            "href=\"#experience\"",
            "href=\"#skills\"",
            "href=\"#contact\"",
        ] {
            assert!(PAGE.contains(href), "nav missing {href}");
        }
    }

    #[test]
    fn page_has_theme_toggle_button_with_aria_pressed() {
        assert!(PAGE.contains("<button id=\"theme-toggle\" type=\"button\" aria-pressed=\"false\""));
        assert!(PAGE.contains("aria-label=\"Toggle dark theme\""));
    }

    #[test]
    fn page_has_fouc_free_theme_bootstrap_script() {
        // The bootstrap script must live in <head> so the stored theme is
        // applied before first paint (no flash of unstyled/wrong theme).
        let head_start = PAGE.find("<head>").expect("page missing <head>");
        let head_end = PAGE.find("</head>").expect("page missing </head>");
        let head = &PAGE[head_start..head_end];
        assert!(
            head.contains("localStorage.getItem(\"theme\")"),
            "head missing theme bootstrap"
        );
        assert!(
            head.contains("data-theme"),
            "head bootstrap missing data-theme"
        );
        assert!(head.contains("<script>"), "head missing inline script");
    }

    #[test]
    fn page_persists_theme_choice_and_syncs_aria_pressed() {
        assert!(PAGE.contains("localStorage.setItem(\"theme\", next)"));
        assert!(PAGE.contains("btn.setAttribute(\"aria-pressed\", effectiveTheme() === \"dark\" ? \"true\" : \"false\")"));
        assert!(PAGE.contains("root.setAttribute(\"data-theme\", next)"));
    }

    #[test]
    fn page_defines_explicit_theme_overrides() {
        assert!(PAGE.contains(":root[data-theme=\"light\"]"));
        assert!(PAGE.contains(":root[data-theme=\"dark\"]"));
    }

    #[test]
    fn page_has_seo_meta_tags() {
        for needle in [
            "<meta name=\"description\" content=\"Portfolio of Jay Kumar Patil",
            "<meta name=\"robots\" content=\"index, follow\">",
            "<meta name=\"author\" content=\"Jay Kumar Patil\">",
            "<link rel=\"canonical\" href=\"https://example.com/\">",
        ] {
            assert!(PAGE.contains(needle), "page missing {needle}");
        }
    }

    #[test]
    fn page_has_open_graph_meta_tags() {
        for needle in [
            "<meta property=\"og:type\" content=\"website\">",
            "<meta property=\"og:title\" content=\"Jay Kumar Patil — Portfolio\">",
            "<meta property=\"og:description\" content=",
            "<meta property=\"og:url\" content=\"https://example.com/\">",
            "<meta property=\"og:site_name\" content=",
            "<meta property=\"og:image\" content=\"https://example.com/og-image.png\">",
            "<meta property=\"og:image:alt\" content=",
            "<meta property=\"og:locale\" content=\"en_US\">",
        ] {
            assert!(PAGE.contains(needle), "page missing {needle}");
        }
    }

    #[test]
    fn page_has_twitter_card_meta_tags() {
        for needle in [
            "<meta name=\"twitter:card\" content=\"summary_large_image\">",
            "<meta name=\"twitter:title\" content=",
            "<meta name=\"twitter:description\" content=",
            "<meta name=\"twitter:image\" content=\"https://example.com/og-image.png\">",
        ] {
            assert!(PAGE.contains(needle), "page missing {needle}");
        }
    }

    #[test]
    fn page_has_json_ld_person_structured_data() {
        let start = PAGE
            .find("<script type=\"application/ld+json\">")
            .expect("page missing JSON-LD block");
        let end = PAGE.find("</script>").expect("page missing JSON-LD close");
        let json = &PAGE[start..end];
        for needle in [
            "\"@context\": \"https://schema.org\"",
            "\"@type\": \"Person\"",
            "\"name\": \"Jay Kumar Patil\"",
            "\"jobTitle\": \"Platform / Software Engineer\"",
            "\"sameAs\": [\"https://github.com/example\"]",
            "\"knowsAbout\":",
        ] {
            assert!(json.contains(needle), "JSON-LD missing {needle}");
        }
    }

    #[test]
    fn seo_meta_tags_live_in_head() {
        let head_start = PAGE.find("<head>").expect("page missing <head>");
        let head_end = PAGE.find("</head>").expect("page missing </head>");
        let head = &PAGE[head_start..head_end];
        assert!(head.contains("og:title"), "og:title must be in <head>");
        assert!(
            head.contains("twitter:card"),
            "twitter:card must be in <head>"
        );
        assert!(
            head.contains("application/ld+json"),
            "JSON-LD must be in <head>"
        );
    }

    #[test]
    fn relative_luminance_matches_wcag_reference_values() {
        // Reference points from the WCAG 2.x contrast specification.
        assert!((relative_luminance("#000000") - 0.0).abs() < 1e-9);
        assert!((relative_luminance("#ffffff") - 1.0).abs() < 1e-9);
        // Mid-gray #808080 has luminance ~0.2159.
        assert!((relative_luminance("#808080") - 0.21586).abs() < 1e-4);
    }

    #[test]
    fn contrast_ratio_matches_wcag_reference_values() {
        // Black on white must be exactly 21:1.
        assert!((contrast_ratio("#000000", "#ffffff") - 21.0).abs() < 1e-9);
        // Identical colors give 1:1, and the ratio is symmetric.
        assert!((contrast_ratio("#1a1a2e", "#1a1a2e") - 1.0).abs() < 1e-9);
        let a = contrast_ratio("#0b6e4f", "#ffffff");
        let b = contrast_ratio("#ffffff", "#0b6e4f");
        assert!((a - b).abs() < 1e-9);
    }

    #[test]
    fn root_color_tokens_parses_page_theme_variables() {
        let tokens = root_color_tokens(PAGE);
        for name in ["bg", "fg", "accent", "muted", "card"] {
            assert!(tokens.contains_key(name), "missing --{name} token");
        }
        assert_eq!(tokens.get("bg").map(String::as_str), Some("#ffffff"));
        assert_eq!(tokens.get("fg").map(String::as_str), Some("#1a1a2e"));
    }

    #[test]
    fn light_theme_text_meets_wcag_aa_contrast() {
        let tokens = root_color_tokens(PAGE);
        let get = |name: &str| tokens.get(name).cloned().expect("token present");
        // WCAG AA requires >= 4.5:1 for normal text.
        for fg in ["fg", "accent", "muted"] {
            for bg in ["bg", "card"] {
                let ratio = contrast_ratio(&get(fg), &get(bg));
                assert!(
                    ratio >= 4.5,
                    "light theme --{fg} on --{bg} has contrast {ratio:.2}:1 (< 4.5:1)"
                );
            }
        }
    }

    #[test]
    fn dark_theme_text_meets_wcag_aa_contrast() {
        // Reuse the parser on the dark token block by locating the
        // `prefers-color-scheme: dark` override in the page CSS.
        let marker = "@media (prefers-color-scheme: dark)";
        let start = PAGE.find(marker).expect("page missing dark media query");
        let block = &PAGE[start..];
        let tokens = root_color_tokens(block);
        let get = |name: &str| tokens.get(name).cloned().expect("token present");
        for fg in ["fg", "accent", "muted"] {
            for bg in ["bg", "card"] {
                let ratio = contrast_ratio(&get(fg), &get(bg));
                assert!(
                    ratio >= 4.5,
                    "dark theme --{fg} on --{bg} has contrast {ratio:.2}:1 (< 4.5:1)"
                );
            }
        }
    }

    #[test]
    fn theme_toggle_hover_state_meets_wcag_aa_contrast() {
        // The toggle button swaps fg/bg on hover; both themes must keep
        // >= 4.5:1 for that inverted pairing.
        let tokens = root_color_tokens(PAGE);
        let get = |name: &str| tokens.get(name).cloned().expect("token present");
        assert!(contrast_ratio(&get("bg"), &get("accent")) >= 4.5);
        assert!(contrast_ratio(&get("accent"), &get("bg")) >= 4.5);
    }

    #[test]
    fn page_uses_responsive_grid_and_flexbox() {
        assert!(PAGE.contains("display: grid"));
        assert!(PAGE.contains("grid-template-columns"));
        assert!(PAGE.contains("display: flex"));
        assert!(PAGE.contains("@media (min-width: 40rem)"));
    }
}
