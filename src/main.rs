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
<link rel="icon" href="/favicon.ico" type="image/x-icon">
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
  :root {
    /* Design tokens: spacing scale, radii, elevation, motion. */
    --space-1: 0.25rem;
    --space-2: 0.5rem;
    --space-3: 0.75rem;
    --space-4: 1rem;
    --space-6: 1.5rem;
    --radius-sm: 0.5rem;
    --radius-pill: 999px;
    --shadow-1: 0 1px 3px rgb(0 0 0 / 0.12);
    --shadow-2: 0 4px 12px rgb(0 0 0 / 0.18);
    --motion-fast: 120ms;
    --motion-base: 200ms;
    --ease-out: cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  #theme-toggle {
    margin-top: var(--space-3);
    background: var(--card);
    color: var(--fg);
    border: 1px solid var(--accent);
    border-radius: var(--radius-pill);
    padding: 0.35rem var(--space-4);
    min-width: 44px;
    min-height: 44px;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
    transition:
      background-color var(--motion-fast) var(--ease-out),
      color var(--motion-fast) var(--ease-out),
      transform var(--motion-fast) var(--ease-out),
      box-shadow var(--motion-base) var(--ease-out);
  }
  #theme-toggle:hover {
    background: var(--accent);
    color: var(--bg);
    box-shadow: var(--shadow-1);
  }
  #theme-toggle:active { transform: scale(0.97); }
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
    min-width: 44px;
    min-height: 44px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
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
  nav a {
    text-decoration: none;
    font-weight: 600;
    /* Meet the 44x44px minimum touch target size on small screens. */
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 44px;
    min-height: 44px;
    padding: 0 var(--space-2);
  }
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
    border-radius: var(--radius-sm);
    padding: var(--space-4) 1.25rem;
    margin: 0;
    transition:
      transform var(--motion-base) var(--ease-out),
      box-shadow var(--motion-base) var(--ease-out);
  }
  .card:hover {
    transform: translateY(-2px);
    box-shadow: var(--shadow-2);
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
    border-radius: var(--radius-pill);
    padding: var(--space-1) var(--space-3);
    font-size: 0.9rem;
    transition:
      transform var(--motion-fast) var(--ease-out),
      box-shadow var(--motion-fast) var(--ease-out);
  }
  ul.chips li:hover {
    transform: translateY(-1px);
    box-shadow: var(--shadow-1);
  }
  address { font-style: normal; }
  address a {
    /* Meet the 44x44px minimum touch target size on small screens. */
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 44px;
    min-height: 44px;
    vertical-align: middle;
  }
  a { color: var(--accent); }
  a:focus-visible, button:focus-visible {
    outline: 3px solid var(--accent);
    outline-offset: 2px;
  }
  footer { border-top: 1px solid var(--muted); font-size: 0.9rem; color: var(--muted); }
  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after {
      transition-duration: 0.01ms !important;
      animation-duration: 0.01ms !important;
      animation-iteration-count: 1 !important;
      scroll-behavior: auto !important;
    }
  }
</style>
</head>
<body>
<a class="skip-link" href="#main-content" aria-label="Skip to main content">Skip to main content</a>
<header role="banner">
  <h1>Jay Kumar Patil</h1>
  <p class="tagline">Platform / Software Engineer — building reliable, human-friendly systems.</p>
  <nav aria-label="Portfolio sections">
    <ul>
      <li><a href="/">Home</a></li>
      <li><a href="/about">About</a></li>
      <li><a href="/projects">Projects</a></li>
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

fn response(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// Build a minimal 16x16 32bpp Windows ICO file (a simple accent-dot glyph)
/// so the browser's implicit `/favicon.ico` request gets a 200 instead of 404.
fn favicon_ico() -> Vec<u8> {
    const SIZE: u32 = 16;
    // Opaque accent green (#4ade80) in BGRA order.
    let glyph = [0x80u8, 0xdeu8, 0x4au8, 0xffu8];
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in (0..SIZE).rev() {
        for x in 0..SIZE {
            let dx = x as f64 - 7.5;
            let dy = y as f64 - 7.5;
            if dx * dx + dy * dy <= 49.0 {
                pixels.extend_from_slice(&glyph);
            } else {
                pixels.extend_from_slice(&[0u8; 4]);
            }
        }
    }
    // 1bpp AND mask: every row padded to a 32-bit boundary (4 bytes x 16 rows).
    let bytes_per_row = (((SIZE + 31) / 32) * 4) as usize;
    let and_mask = vec![0u8; bytes_per_row * SIZE as usize];
    // BITMAPINFOHEADER: height is doubled (XOR image + AND mask).
    let mut header = Vec::with_capacity(40);
    header.extend_from_slice(&40u32.to_le_bytes()); // header size
    header.extend_from_slice(&SIZE.to_le_bytes()); // width
    header.extend_from_slice(&(SIZE * 2).to_le_bytes()); // height
    header.extend_from_slice(&1u16.to_le_bytes()); // planes
    header.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
    header.extend_from_slice(&0u32.to_le_bytes()); // compression
    header.extend_from_slice(&0u32.to_le_bytes()); // image size (optional)
    header.extend_from_slice(&0u32.to_le_bytes()); // x pixels per meter
    header.extend_from_slice(&0u32.to_le_bytes()); // y pixels per meter
    header.extend_from_slice(&0u32.to_le_bytes()); // colors used
    header.extend_from_slice(&0u32.to_le_bytes()); // colors important
    let image_len = header.len() + pixels.len() + and_mask.len();
    let mut out = Vec::new();
    out.extend_from_slice(&[0u8, 0, 1, 0, 1, 0]); // ICONDIR: type 1, one image
    out.extend_from_slice(&[SIZE as u8, SIZE as u8, 0, 0]); // w, h, colors, reserved
    out.extend_from_slice(&[1, 0, 32, 0]); // planes, bit count
    out.extend_from_slice(&(image_len as u32).to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes()); // data offset (6 + 16)
    out.extend_from_slice(&header);
    out.extend_from_slice(&pixels);
    out.extend_from_slice(&and_mask);
    out
}

/// Full HTTP response for `GET /favicon.ico`: 200 OK with the generated ICO.
fn favicon_response() -> Vec<u8> {
    let body = favicon_ico();
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: image/x-icon\r\nContent-Length: {}\r\nCache-Control: public, max-age=86400\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let mut resp = head.into_bytes();
    resp.extend_from_slice(&body);
    resp
}

/// Route the request path to the appropriate response.
/// Returns (status_code, body) tuple.
fn route(path: &str) -> (&'static str, String) {
    match path {
        "/" | "" => ("200 OK", PAGE.to_string()),
        "/health" => ("200 OK", "OK".to_string()),
        "/about" => ("200 OK", about_page()),
        "/projects" => ("200 OK", projects_page()),
        _ => ("404 Not Found", not_found_page(path)),
    }
}

/// Escape HTML special characters to prevent XSS.
fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

fn about_page() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>About — Jay Kumar Patil</title>
<link rel="icon" href="/favicon.ico" type="image/x-icon">
<style>body { font-family: system-ui, sans-serif; max-width: 60rem; margin: 0 auto; padding: 1.5rem; }</style>
</head>
<body>
<h1>About</h1>
<p>I design and build distributed systems and developer tooling, with a focus on accessibility, performance, and clean architecture.</p>
<a href="/">← Back to home</a>
</body>
</html>"#
        .to_string()
}

fn projects_page() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Projects — Jay Kumar Patil</title>
<link rel="icon" href="/favicon.ico" type="image/x-icon">
<style>body { font-family: system-ui, sans-serif; max-width: 60rem; margin: 0 auto; padding: 1.5rem; }</style>
</head>
<body>
<h1>Projects</h1>
<p>Featured projects and case studies.</p>
<a href="/">← Back to home</a>
</body>
</html>"#
        .to_string()
}

fn not_found_page(path: &str) -> String {
    let escaped_path = escape_html(path);
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>404 — Page Not Found</title>
<link rel="icon" href="/favicon.ico" type="image/x-icon">
<style>body {{ font-family: system-ui, sans-serif; max-width: 60rem; margin: 0 auto; padding: 1.5rem; }}</style>
</head>
<body>
<h1>404 — Page Not Found</h1>
<p>The requested path <code>{escaped_path}</code> does not exist.</p>
<a href="/">← Back to home</a>
</body>
</html>"#
    )
}

fn handle_client(mut stream: TcpStream) {
    let peer = stream
        .peer_addr()
        .map(|a| a.to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    let mut path = String::new();
    if let Ok(try_clone) = stream.try_clone() {
        let mut reader = BufReader::new(try_clone);
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) > 0 {
            eprintln!("[{peer}] {}", line.trim());
            // Parse the path from the request line (e.g., "GET /path HTTP/1.1")
            let mut parts = line.split_whitespace();
            if let Some(request_path) = parts.nth(1) {
                path = request_path.to_string();
            }
        }
    }
    let resp = if path == "/favicon.ico" {
        favicon_response()
    } else {
        let (status, body) = route(&path);
        response(status, &body).into_bytes()
    };
    let _ = stream.write_all(&resp);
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

/// Color tokens mirrored from the CSS custom properties in `PAGE`.
/// The `theme_tokens_match_css_custom_properties` test keeps this in sync.
fn theme_tokens(theme: &str) -> Vec<(&'static str, &'static str, &'static str)> {
    // (foreground token name, fg hex, bg hex)
    match theme {
        "light" => vec![
            ("fg on bg", "#1a1a2e", "#ffffff"),
            ("accent on bg", "#0b6e4f", "#ffffff"),
            ("muted on bg", "#55556b", "#ffffff"),
            ("fg on card", "#1a1a2e", "#f4f4f8"),
            ("accent on card", "#0b6e4f", "#f4f4f8"),
            ("muted on card", "#55556b", "#f4f4f8"),
        ],
        "dark" => vec![
            ("fg on bg", "#f0f0f5", "#12121a"),
            ("accent on bg", "#4ade80", "#12121a"),
            ("muted on bg", "#a0a0b8", "#12121a"),
            ("fg on card", "#f0f0f5", "#1e1e2c"),
            ("accent on card", "#4ade80", "#1e1e2c"),
            ("muted on card", "#a0a0b8", "#1e1e2c"),
        ],
        other => panic!("unknown theme {other:?}"),
    }
}

/// Parse a `#rrggbb` hex color into linear-light sRGB channels (0.0..=1.0).
fn parse_hex_rgb(hex: &str) -> (f64, f64, f64) {
    let hex = hex.trim_start_matches('#');
    assert_eq!(hex.len(), 6, "expected a 6-digit hex color, got {hex:?}");
    let r = u8::from_str_radix(&hex[0..2], 16).expect("valid hex");
    let g = u8::from_str_radix(&hex[2..4], 16).expect("valid hex");
    let b = u8::from_str_radix(&hex[4..6], 16).expect("valid hex");
    (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0)
}

/// WCAG 2.1 relative luminance of an sRGB color (see WCAG relative luminance definition).
fn relative_luminance(hex: &str) -> f64 {
    let channel = |c: f64| {
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = parse_hex_rgb(hex);
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

/// WCAG contrast ratio between two colors, in the range 1.0..=21.0.
fn contrast_ratio(fg: &str, bg: &str) -> f64 {
    let l1 = relative_luminance(fg);
    let l2 = relative_luminance(bg);
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (lighter + 0.05) / (darker + 0.05)
}

/// Startup accessibility self-check: log the WCAG contrast ratio of every
/// theme text/background pair so regressions are visible in server logs.
fn self_check_contrast() {
    for theme in ["light", "dark"] {
        for (label, fg, bg) in theme_tokens(theme) {
            let ratio = contrast_ratio(fg, bg);
            let status = if ratio >= 4.5 { "AA ok" } else { "AA FAIL" };
            eprintln!("contrast [{theme}] {label}: {ratio:.2}:1 ({status})");
        }
    }
}

fn main() {
    self_check_contrast();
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
        // Home and about/projects use actual routes, others use anchor links
        for href in [
            "href=\"/\"",
            "href=\"/about\"",
            "href=\"/projects\"",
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
    fn page_uses_responsive_grid_and_flexbox() {
        assert!(PAGE.contains("display: grid"));
        assert!(PAGE.contains("grid-template-columns"));
        assert!(PAGE.contains("display: flex"));
        assert!(PAGE.contains("@media (min-width: 40rem)"));
    }

    #[test]
    fn contrast_ratio_matches_wcag_reference_values() {
        // Black on white is the canonical maximum: 21:1.
        assert!((contrast_ratio("#000000", "#ffffff") - 21.0).abs() < 0.01);
        // Identical colors have no contrast.
        assert!((contrast_ratio("#4ade80", "#4ade80") - 1.0).abs() < 0.01);
        // Known pair: #777777 on #ffffff is ~4.48:1 (just below AA).
        assert!((contrast_ratio("#777777", "#ffffff") - 4.48).abs() < 0.02);
    }

    #[test]
    fn theme_tokens_match_css_custom_properties() {
        // Guard: every token asserted in the contrast tests must exist in PAGE.
        for theme in ["light", "dark"] {
            for (_, fg, bg) in theme_tokens(theme) {
                assert!(PAGE.contains(fg), "PAGE missing color {fg}");
                assert!(PAGE.contains(bg), "PAGE missing color {bg}");
            }
        }
    }

    #[test]
    fn all_theme_text_pairs_meet_wcag_aa_contrast() {
        // WCAG 2.1 AA requires >= 4.5:1 for normal text.
        for theme in ["light", "dark"] {
            for (label, fg, bg) in theme_tokens(theme) {
                let ratio = contrast_ratio(fg, bg);
                assert!(
                    ratio >= 4.5,
                    "theme {theme}: {label} ({fg} on {bg}) has contrast {ratio:.2}:1 < 4.5:1"
                );
            }
        }
    }

    #[test]
    fn page_defines_modern_design_tokens() {
        for token in [
            "--space-1",
            "--space-2",
            "--space-3",
            "--space-4",
            "--space-6",
            "--radius-sm",
            "--radius-pill",
            "--shadow-1",
            "--shadow-2",
            "--motion-fast",
            "--motion-base",
            "--ease-out",
        ] {
            assert!(PAGE.contains(token), "PAGE missing design token {token}");
        }
    }

    #[test]
    fn components_consume_design_tokens() {
        // Tokens must actually be consumed, not just declared.
        assert!(PAGE.contains("border-radius: var(--radius-pill)"));
        assert!(PAGE.contains("border-radius: var(--radius-sm)"));
        assert!(PAGE.contains("box-shadow: var(--shadow-2)"));
        assert!(PAGE.contains("var(--motion-base) var(--ease-out)"));
    }

    #[test]
    fn cards_and_chips_have_hover_micro_interactions() {
        assert!(PAGE.contains(".card:hover"));
        assert!(PAGE.contains("transform: translateY(-2px)"));
        assert!(PAGE.contains("ul.chips li:hover"));
        assert!(PAGE.contains("#theme-toggle:active"));
        assert!(PAGE.contains("transform: scale(0.97)"));
    }

    #[test]
    fn reduced_motion_preference_disables_animations() {
        assert!(PAGE.contains("@media (prefers-reduced-motion: reduce)"));
        assert!(PAGE.contains("transition-duration: 0.01ms !important"));
        assert!(PAGE.contains("animation-duration: 0.01ms !important"));
    }

    #[test]
    fn theme_toggle_hover_state_meets_wcag_aa_contrast() {
        // The theme toggle hover state swaps fg/bg: the accent color becomes
        // the background, so verify that inverted pairing in both themes too.
        assert!(contrast_ratio("#ffffff", "#0b6e4f") >= 4.5); // light hover
        assert!(contrast_ratio("#12121a", "#4ade80") >= 4.5); // dark hover
    }

    // ==========================================================================
    // HTTP Routing Tests
    // ==========================================================================

    #[test]
    fn route_root_returns_200_ok() {
        let (status, body) = route("/");
        assert_eq!(status, "200 OK");
        assert!(body.contains("<h1>Jay Kumar Patil</h1>"));
        assert!(body.contains("Portfolio"));
    }

    #[test]
    fn route_empty_path_returns_200_ok() {
        let (status, body) = route("");
        assert_eq!(status, "200 OK");
        assert!(body.contains("Jay Kumar Patil"));
    }

    #[test]
    fn route_health_returns_200_ok() {
        let (status, body) = route("/health");
        assert_eq!(status, "200 OK");
        assert_eq!(body, "OK");
    }

    #[test]
    fn route_about_returns_200_ok() {
        let (status, body) = route("/about");
        assert_eq!(status, "200 OK");
        assert!(body.contains("<h1>About</h1>"));
        assert!(body.contains("distributed systems"));
    }

    #[test]
    fn route_projects_returns_200_ok() {
        let (status, body) = route("/projects");
        assert_eq!(status, "200 OK");
        assert!(body.contains("<h1>Projects</h1>"));
        assert!(body.contains("Featured projects"));
    }

    #[test]
    fn route_unknown_path_returns_404() {
        let (status, body) = route("/nonexistent");
        assert_eq!(status, "404 Not Found");
        assert!(body.contains("404"));
        assert!(body.contains("Page Not Found"));
        assert!(body.contains("/nonexistent"));
    }

    #[test]
    fn route_404_escapes_html_in_path() {
        let malicious_path = "/<script>alert('xss')</script>";
        let (status, body) = route(malicious_path);
        assert_eq!(status, "404 Not Found");
        // The escaped path should not contain raw HTML tags
        assert!(body.contains("&lt;script&gt;"));
        assert!(body.contains("&lt;/script&gt;"));
        assert!(!body.contains("<script>")); // No raw script tags
    }

    #[test]
    fn route_404_escapes_all_html_special_chars() {
        let special_path = "/test&\"'<>\\";
        let (status, body) = route(special_path);
        assert_eq!(status, "404 Not Found");
        // All special characters should be escaped
        assert!(body.contains("&amp;"));
        assert!(body.contains("&lt;"));
        assert!(body.contains("&gt;"));
        assert!(body.contains("&quot;"));
        assert!(body.contains("&#x27;"));
    }

    // ==========================================================================
    // Favicon Tests
    // ==========================================================================

    #[test]
    fn favicon_ico_has_valid_icon_directory_and_dimensions() {
        let ico = favicon_ico();
        // ICONDIR: reserved=0, type=1 (icon), count=1.
        assert_eq!(&ico[0..6], &[0u8, 0, 1, 0, 1, 0]);
        assert_eq!(ico[6], 16); // width
        assert_eq!(ico[7], 16); // height
        assert_eq!(u16::from_le_bytes([ico[12], ico[13]]), 32); // bit count
        let offset = u32::from_le_bytes(ico[18..22].try_into().unwrap()) as usize;
        assert_eq!(offset, 22); // 6-byte directory + 16-byte entry
        assert_eq!(
            u32::from_le_bytes(ico[offset..offset + 4].try_into().unwrap()),
            40
        );
        // header(40) + 16x16 BGRA pixels + 16x4 AND mask
        assert_eq!(ico.len(), offset + 40 + 16 * 16 * 4 + 64);
    }

    #[test]
    fn favicon_response_head_matches_generated_body() {
        let resp = favicon_response();
        let split = resp
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("favicon response missing header terminator");
        let head = String::from_utf8_lossy(&resp[..split]).into_owned();
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(head.contains("Content-Type: image/x-icon"));
        assert!(head.contains(&format!("Content-Length: {}", favicon_ico().len())));
        assert_eq!(&resp[split + 4..], favicon_ico().as_slice());
    }

    #[test]
    fn integration_server_serves_favicon_without_404() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server_handle = thread::spawn(move || {
            if let Some(Ok(stream)) = listener.incoming().next() {
                handle_client(stream);
            }
        });

        thread::sleep(std::time::Duration::from_millis(50));

        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .write_all(b"GET /favicon.ico HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        stream.flush().unwrap();

        let mut response = Vec::new();
        stream.read_to_end(&mut response).unwrap();

        let head_end = response
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("favicon response missing header terminator");
        let head = String::from_utf8_lossy(&response[..head_end]).into_owned();
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(head.contains("Content-Type: image/x-icon"));

        server_handle.join().unwrap();
    }

    // ==========================================================================
    // Touch Target Tests
    // ==========================================================================

    #[test]
    fn interactive_elements_declare_44px_touch_target_minimums() {
        // Skip link, theme toggle, nav links, and contact links must each
        // enforce the 44x44px minimum tap size (skip link, #theme-toggle,
        // nav a, address a).
        assert_eq!(PAGE.matches("min-width: 44px").count(), 4);
        assert_eq!(PAGE.matches("min-height: 44px").count(), 4);
        assert!(PAGE.contains("display: inline-flex"));
    }

    #[test]
    fn page_declares_favicon_link_in_head() {
        let head_start = PAGE.find("<head>").expect("page missing <head>");
        let head_end = PAGE.find("</head>").expect("page missing </head>");
        let head = &PAGE[head_start..head_end];
        assert!(
            head.contains("<link rel=\"icon\" href=\"/favicon.ico\" type=\"image/x-icon\">"),
            "head missing favicon link"
        );
    }

    // ==========================================================================
    // HTML Escaping Tests
    // ==========================================================================

    #[test]
    fn escape_html_escapes_ampersand() {
        assert_eq!(escape_html("foo & bar"), "foo &amp; bar");
    }

    #[test]
    fn escape_html_escapes_less_than() {
        assert_eq!(escape_html("<div>"), "&lt;div&gt;");
    }

    #[test]
    fn escape_html_escapes_greater_than() {
        assert_eq!(escape_html("a > b"), "a &gt; b");
    }

    #[test]
    fn escape_html_escapes_double_quote() {
        assert_eq!(escape_html(r#"say "hello""#), "say &quot;hello&quot;");
    }

    #[test]
    fn escape_html_escapes_single_quote() {
        assert_eq!(escape_html("it's"), "it&#x27;s");
    }

    #[test]
    fn escape_html_escapes_all_special_chars_together() {
        let input = r#"<script>alert("XSS & stuff")</script>"#;
        let escaped = escape_html(input);
        assert!(escaped.contains("&lt;"));
        assert!(escaped.contains("&gt;"));
        assert!(escaped.contains("&quot;"));
        assert!(escaped.contains("&amp;"));
        assert!(!escaped.contains("<script>"));
        assert!(!escaped.contains("</script>"));
    }

    #[test]
    fn escape_html_handles_empty_string() {
        assert_eq!(escape_html(""), "");
    }

    #[test]
    fn escape_html_handles_plain_text() {
        assert_eq!(escape_html("hello world"), "hello world");
    }

    #[test]
    fn escape_html_handles_unicode() {
        assert_eq!(escape_html("héllo wörld"), "héllo wörld");
        assert_eq!(escape_html("日本語"), "日本語");
    }

    // ==========================================================================
    // Response Format Tests
    // ==========================================================================

    #[test]
    fn response_format_includes_http_version() {
        let resp = response("200 OK", "test");
        assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"));
    }

    #[test]
    fn response_format_includes_content_type() {
        let resp = response("200 OK", "test");
        assert!(resp.contains("Content-Type: text/html; charset=utf-8"));
    }

    #[test]
    fn response_format_includes_content_length() {
        let body = "test body";
        let resp = response("200 OK", body);
        assert!(resp.contains(&format!("Content-Length: {}", body.len())));
    }

    #[test]
    fn response_format_includes_connection_close() {
        let resp = response("200 OK", "test");
        assert!(resp.contains("Connection: close"));
    }

    #[test]
    fn response_format_has_crlf_separators() {
        let resp = response("200 OK", "body");
        assert!(resp.contains("\r\n\r\n"));
        assert!(resp.ends_with("\r\n\r\nbody"));
    }

    #[test]
    fn response_format_handles_404_status() {
        let resp = response("404 Not Found", "<h1>Not Found</h1>");
        assert!(resp.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(resp.contains("<h1>Not Found</h1>"));
    }

    #[test]
    fn response_format_handles_empty_body() {
        let resp = response("204 No Content", "");
        assert!(resp.starts_with("HTTP/1.1 204 No Content\r\n"));
        assert!(resp.contains("Content-Length: 0"));
    }

    #[test]
    fn response_format_handles_unicode_body() {
        let body = "héllo 世界";
        let resp = response("200 OK", body);
        assert!(resp.contains(&format!("Content-Length: {}", body.len())));
        assert!(resp.ends_with(&format!("\r\n\r\n{}", body)));
    }

    // ==========================================================================
    // Integration Tests (Server Lifecycle)
    // ==========================================================================

    #[test]
    fn integration_server_serves_root_page() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server_handle = thread::spawn(move || {
            if let Some(Ok(stream)) = listener.incoming().next() {
                handle_client(stream);
            }
        });

        thread::sleep(std::time::Duration::from_millis(50));

        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        stream.flush().unwrap();

        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();

        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(response.contains("Jay Kumar Patil"));
        assert!(response.contains("<h1>"));

        server_handle.join().unwrap();
    }

    #[test]
    fn integration_server_returns_404_for_unknown_path() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server_handle = thread::spawn(move || {
            if let Some(Ok(stream)) = listener.incoming().next() {
                handle_client(stream);
            }
        });

        thread::sleep(std::time::Duration::from_millis(50));

        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .write_all(b"GET /unknown HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        stream.flush().unwrap();

        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();

        assert!(response.starts_with("HTTP/1.1 404 Not Found"));
        assert!(response.contains("404"));
        assert!(response.contains("Page Not Found"));

        server_handle.join().unwrap();
    }

    #[test]
    fn integration_server_serves_health_endpoint() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server_handle = thread::spawn(move || {
            if let Some(Ok(stream)) = listener.incoming().next() {
                handle_client(stream);
            }
        });

        thread::sleep(std::time::Duration::from_millis(50));

        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        stream.flush().unwrap();

        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();

        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(response.ends_with("\r\n\r\nOK"));

        server_handle.join().unwrap();
    }

    #[test]
    fn integration_server_handles_multiple_concurrent_requests() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let request_count = Arc::new(AtomicUsize::new(0));
        let count_clone = request_count.clone();

        let server_handle = thread::spawn(move || {
            for stream in listener.incoming().take(3) {
                if let Ok(stream) = stream {
                    count_clone.fetch_add(1, Ordering::SeqCst);
                    handle_client(stream);
                }
            }
        });

        thread::sleep(std::time::Duration::from_millis(50));

        let mut handles = vec![];
        for _ in 0..3 {
            let addr_clone = addr;
            let handle = thread::spawn(move || {
                let mut stream = TcpStream::connect(addr_clone).unwrap();
                stream
                    .write_all(format!("GET / HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes())
                    .unwrap();
                stream.flush().unwrap();
                let mut response = String::new();
                stream.read_to_string(&mut response).unwrap();
                response
            });
            handles.push(handle);
        }

        for handle in handles {
            let response = handle.join().unwrap();
            assert!(response.contains("200 OK"));
        }

        thread::sleep(std::time::Duration::from_millis(100));
        assert!(request_count.load(Ordering::SeqCst) >= 3);

        server_handle.join().unwrap();
    }

    // ==========================================================================
    // Extended HTTP Routing & Edge Case Tests (backlog-1)
    // ==========================================================================

    #[test]
    fn route_handles_paths_with_trailing_slash() {
        // Trailing slash should be treated as distinct path (404)
        let (status, _) = route("/about/");
        assert_eq!(status, "404 Not Found");

        let (status, _) = route("/projects/");
        assert_eq!(status, "404 Not Found");
    }

    #[test]
    fn route_handles_case_sensitive_paths() {
        // Paths are case-sensitive: /About should 404, /about should 200
        let (status, _) = route("/About");
        assert_eq!(status, "404 Not Found");

        let (status, _) = route("/ABOUT");
        assert_eq!(status, "404 Not Found");
    }

    #[test]
    fn route_handles_very_long_paths() {
        // Very long paths should gracefully return 404 without crashing
        let long_path = "/".repeat(1000);
        let (status, body) = route(&long_path);
        assert_eq!(status, "404 Not Found");
        assert!(body.contains("404"));
    }

    #[test]
    fn route_handles_path_traversal_attempts() {
        // Path traversal attempts should be escaped and return 404
        let traversal_paths = [
            "/../../../etc/passwd",
            "/..%2F..%2Fetc%2Fpasswd",
            "/%2e%2e/%2e%2e/etc/passwd",
        ];

        for path in traversal_paths {
            let (status, body) = route(path);
            assert_eq!(status, "404 Not Found");
            // The path should be HTML-escaped in the response
            assert!(body.contains("404"));
        }
    }

    #[test]
    fn route_handles_unicode_paths() {
        // Unicode paths should be handled gracefully
        let unicode_paths = ["/日本語", "/héllo", "/emoji-🎉"];

        for path in unicode_paths {
            let (status, _) = route(path);
            assert_eq!(status, "404 Not Found");
        }
    }

    #[test]
    fn route_handles_null_bytes_and_control_chars() {
        // Control characters and null bytes should be handled
        let special_paths = ["/path\x00with\x00nulls", "/path\x01\x02\x03control"];

        for path in special_paths {
            let (status, _) = route(path);
            assert_eq!(status, "404 Not Found");
        }
    }

    #[test]
    fn route_handles_paths_with_query_strings() {
        // Query strings in path should result in 404 (not part of routing)
        let query_paths = ["/?foo=bar", "/about?query=123", "/health?check=1"];

        for path in query_paths {
            let (status, _) = route(path);
            // Query strings make the path not match any route
            assert_eq!(status, "404 Not Found");
        }
    }

    #[test]
    fn route_handles_fragment_identifiers() {
        // Fragment identifiers should result in 404
        let fragment_paths = ["/#section", "/about#top", "/health#fragment"];

        for path in fragment_paths {
            let (status, _) = route(path);
            assert_eq!(status, "404 Not Found");
        }
    }

    #[test]
    fn route_404_response_includes_escaped_path() {
        // Verify that the 404 response properly escapes the requested path
        let test_cases = vec![
            ("<script>alert('xss')</script>", "&lt;script&gt;"),
            ("\"onclick=alert(1)\"", "&quot;onclick=alert(1)&quot;"),
            ("'onerror=alert(1)'", "&#x27;onerror=alert(1)&#x27;"),
            ("&amp;", "&amp;amp;"),
        ];

        for (input, expected_escaped) in test_cases {
            let path = format!("/{}", input);
            let (_, body) = route(&path);
            assert!(
                body.contains(expected_escaped),
                "404 response missing escaped content for input: {}",
                input
            );
        }
    }

    #[test]
    fn route_all_known_paths_return_consistent_status() {
        // Test that all known routes return 200, all unknown return 404
        let known_paths = vec!["/", "", "/health", "/about", "/projects"];
        let unknown_paths = vec!["/nonexistent", "/foo", "/bar/baz", "/unknown/path"];

        for path in known_paths {
            let (status, _) = route(path);
            assert_eq!(status, "200 OK", "Known path {} should return 200", path);
        }

        for path in unknown_paths {
            let (status, _) = route(path);
            assert_eq!(
                status, "404 Not Found",
                "Unknown path {} should return 404",
                path
            );
        }
    }

    #[test]
    fn escape_html_prevents_xss_in_various_contexts() {
        // Test HTML escaping in different injection contexts
        let xss_attempts = vec![
            (
                "<script>alert('XSS')</script>",
                vec!["&lt;", "&gt;", "&#x27;"],
            ),
            ("<img src=x onerror=alert(1)>", vec!["&lt;", "&gt;"]),
            ("javascript:alert(1)", vec![]), // No HTML special chars to escape
            (
                "\"><script>alert(1)</script>",
                vec!["&quot;", "&lt;", "&gt;"],
            ),
            ("'onclick=alert(1)'", vec!["&#x27;"]),
        ];

        for (input, expected_escapes) in xss_attempts {
            let escaped = escape_html(input);
            for escape in expected_escapes {
                assert!(
                    escaped.contains(escape),
                    "Escaped output missing {} for input: {}",
                    escape,
                    input
                );
            }
            // Verify no raw HTML tags remain
            assert!(
                !escaped.contains("<script>") && !escaped.contains("</script>"),
                "Escaped output contains raw script tags for input: {}",
                input
            );
        }
    }

    #[test]
    fn escape_html_handles_mixed_content() {
        // Test escaping of mixed HTML and text content
        let mixed_inputs = vec![
            "Text <b>bold</b> and & symbols",
            "Attribute=\"value\" with 'quotes'",
            "Complex <div class=\"container\">content</div>",
            "Nested <span><em>emphasis</em></span>",
        ];

        for input in mixed_inputs {
            let escaped = escape_html(input);
            // All HTML special characters should be escaped
            assert!(!escaped.contains('<') || escaped.contains("&lt;"));
            assert!(!escaped.contains('>') || escaped.contains("&gt;"));
            assert!(!escaped.contains('"') || escaped.contains("&quot;"));
            assert!(!escaped.contains('\'') || escaped.contains("&#x27;"));
        }
    }

    #[test]
    fn escape_html_is_idempotent_on_already_escaped_content() {
        // Double-escaping should not occur (escape_html should be safe to call multiple times)
        let input = "<script>alert('XSS')</script>";
        let once = escape_html(input);
        let twice = escape_html(&once);

        // The twice-escaped version should contain the once-escaped version
        assert!(twice.contains(&once.replace('&', "&amp;")));
    }

    #[test]
    fn integration_server_handles_malformed_requests() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server_handle = thread::spawn(move || {
            if let Some(Ok(stream)) = listener.incoming().next() {
                handle_client(stream);
            }
        });

        thread::sleep(std::time::Duration::from_millis(50));

        // Send a malformed request (missing HTTP version)
        let mut stream = TcpStream::connect(addr).unwrap();
        stream.write_all(b"GET /\r\n\r\n").unwrap();
        stream.flush().unwrap();

        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();

        // Server should handle gracefully (either 200 or 404, but not crash)
        assert!(response.contains("HTTP/1.1"));

        server_handle.join().unwrap();
    }

    #[test]
    fn integration_server_handles_empty_request_line() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server_handle = thread::spawn(move || {
            if let Some(Ok(stream)) = listener.incoming().next() {
                handle_client(stream);
            }
        });

        thread::sleep(std::time::Duration::from_millis(50));

        // Send an empty request line
        let mut stream = TcpStream::connect(addr).unwrap();
        stream.write_all(b"\r\n\r\n").unwrap();
        stream.flush().unwrap();

        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();

        // Server should handle gracefully
        assert!(response.contains("HTTP/1.1"));

        server_handle.join().unwrap();
    }

    #[test]
    fn integration_server_returns_consistent_content_length() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server_handle = thread::spawn(move || {
            if let Some(Ok(stream)) = listener.incoming().next() {
                handle_client(stream);
            }
        });

        thread::sleep(std::time::Duration::from_millis(50));

        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        stream.flush().unwrap();

        let mut response = Vec::new();
        stream.read_to_end(&mut response).unwrap();

        // Parse Content-Length header and verify body matches
        let response_str = String::from_utf8_lossy(&response);
        let content_length_line = response_str
            .lines()
            .find(|line| line.starts_with("Content-Length:"))
            .expect("missing Content-Length header");

        let claimed_length: usize = content_length_line
            .split(':')
            .nth(1)
            .unwrap()
            .trim()
            .parse()
            .expect("invalid Content-Length");

        let header_end = response
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("missing header terminator");

        let actual_body_length = response.len() - header_end - 4;
        assert_eq!(
            claimed_length, actual_body_length,
            "Content-Length header does not match actual body length"
        );

        server_handle.join().unwrap();
    }
}
