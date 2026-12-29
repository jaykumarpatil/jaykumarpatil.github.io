use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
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
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem 1.25rem;
    list-style: none;
    margin: 1rem 0 0;
    padding: 0;
  }
  nav a { text-decoration: none; font-weight: 600; }
  nav a:hover { text-decoration: underline; }
  section { margin: 2rem 0; scroll-margin-top: 1rem; }
  h2 { border-bottom: 1px solid var(--muted); padding-bottom: 0.25rem; }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr));
    gap: 1rem;
  }
  .card {
    background: var(--card);
    border-radius: 0.5rem;
    padding: 1rem 1.25rem;
    margin: 0;
  }
  .card h3 { margin-top: 0; }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .chips li {
    background: var(--card);
    border: 1px solid var(--accent);
    border-radius: 999px;
    padding: 0.25rem 0.75rem;
    font-size: 0.9rem;
  }
  .timeline { list-style: none; margin: 0; padding: 0; }
  .timeline li {
    border-left: 3px solid var(--accent);
    padding: 0.25rem 0 0.25rem 1rem;
    margin: 0.75rem 0;
  }
  .timeline .role { font-weight: 600; }
  .timeline .when { color: var(--muted); font-size: 0.9rem; }
  address { font-style: normal; }
  a { color: var(--accent); }
  a:focus-visible, button:focus-visible {
    outline: 3px solid var(--accent);
    outline-offset: 2px;
  }
  /* Fallback for browsers without :focus-visible support */
  a:focus, button:focus {
    outline: 3px solid var(--accent);
    outline-offset: 2px;
  }
  a:focus:not(:focus-visible), button:focus:not(:focus-visible) {
    outline: none;
  }
  footer { border-top: 1px solid var(--muted); font-size: 0.9rem; color: var(--muted); }
  /* Explicit theme override (set by the toggle script) beats OS preference */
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
  button.theme-toggle {
    margin-top: 1rem;
    background: var(--card);
    color: var(--fg);
    border: 1px solid var(--accent);
    border-radius: 999px;
    padding: 0.35rem 1rem;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  button.theme-toggle[aria-pressed="true"] {
    background: var(--accent);
    color: var(--bg);
  }
</style>
<script>
(function () {
  try {
    var stored = localStorage.getItem('theme');
    var dark = stored === 'dark' ||
      (stored !== 'light' && window.matchMedia('(prefers-color-scheme: dark)').matches);
    document.documentElement.setAttribute('data-theme', dark ? 'dark' : 'light');
  } catch (e) { /* storage unavailable: keep OS preference */ }
})();
</script>
</head>
<body>
<a class="skip-link" href="#main-content">Skip to main content</a>
<header>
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
  <button type="button" class="theme-toggle" id="theme-toggle" aria-pressed="false">
    Dark theme
  </button>
</header>
<main id="main-content" tabindex="-1">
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
      <article class="card">
        <h3>Observability toolkit</h3>
        <p>Structured logging and metrics dashboards for small teams.</p>
      </article>
    </div>
  </section>
  <section id="experience" aria-labelledby="experience-heading">
    <h2 id="experience-heading">Experience</h2>
    <ol class="timeline">
      <li>
        <span class="role">Platform Engineer</span> — <span class="when">2023 &ndash; present</span>
        <p>Own CI/CD and Kubernetes platforms serving internal product teams.</p>
      </li>
      <li>
        <span class="role">Software Engineer</span> — <span class="when">2020 &ndash; 2023</span>
        <p>Built backend services and developer tooling for high-traffic APIs.</p>
      </li>
    </ol>
  </section>
  <section id="skills" aria-labelledby="skills-heading">
    <h2 id="skills-heading">Skills</h2>
    <ul class="chips">
      <li>Rust</li>
      <li>Go</li>
      <li>TypeScript</li>
      <li>Kubernetes</li>
      <li>PostgreSQL</li>
      <li>Observability</li>
    </ul>
  </section>
  <section id="contact" aria-labelledby="contact-heading">
    <h2 id="contact-heading">Contact</h2>
    <address>
      <p>Email: <a href="mailto:jay@example.com">jay@example.com</a></p>
      <p>GitHub: <a href="https://github.com/example" rel="me">github.com/example</a></p>
      <p>LinkedIn: <a href="https://www.linkedin.com/in/example" rel="me">linkedin.com/in/example</a></p>
    </address>
  </section>
</main>
<footer>
  <p>&copy; 2026 Jay Kumar Patil — served from a zero-dependency Rust binary.</p>
</footer>
<script>
(function () {
  var btn = document.getElementById('theme-toggle');
  if (!btn) return;
  function sync() {
    var dark = document.documentElement.getAttribute('data-theme') === 'dark';
    btn.setAttribute('aria-pressed', dark ? 'true' : 'false');
    btn.textContent = dark ? 'Light theme' : 'Dark theme';
  }
  sync();
  btn.addEventListener('click', function () {
    var dark = document.documentElement.getAttribute('data-theme') === 'dark';
    var next = dark ? 'light' : 'dark';
    document.documentElement.setAttribute('data-theme', next);
    try { localStorage.setItem('theme', next); } catch (e) { /* ignore */ }
    sync();
  });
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
            "<header>",
            "<main id=\"main-content\" tabindex=\"-1\">",
            "<footer>",
            "skip-link",
            "prefers-color-scheme: dark",
            "aria-labelledby",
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
            assert!(
                PAGE.contains(&format!("href=\"#{id}\"")),
                "navigation missing link to #{id}"
            );
        }
    }

    #[test]
    fn navigation_is_accessible() {
        assert!(PAGE.contains("<nav aria-label=\"Portfolio sections\">"));
        assert!(PAGE.contains("scroll-margin-top"));
    }

    #[test]
    fn keyboard_focus_states_are_visible() {
        // Skip link targets the focusable main landmark.
        assert!(PAGE.contains("<a class=\"skip-link\" href=\"#main-content\">"));
        assert!(PAGE.contains("<main id=\"main-content\" tabindex=\"-1\">"));
        // Visible focus indicators with a fallback for older browsers.
        assert!(PAGE.contains("a:focus-visible, button:focus-visible"));
        assert!(PAGE.contains("a:focus:not(:focus-visible)"));
        assert!(PAGE.contains("outline: 3px solid var(--accent)"));
    }

    #[test]
    fn theme_toggle_is_present_and_fouc_free() {
        // FOUC-free: theme is applied from localStorage before first paint.
        let head_end = PAGE.find("</head>").expect("page has </head>");
        let head = &PAGE[..head_end];
        assert!(head.contains("localStorage.getItem('theme')"));
        assert!(head.contains("data-theme"));
        // Toggle button exposes pressed state for assistive tech.
        assert!(PAGE.contains("id=\"theme-toggle\""));
        assert!(PAGE.contains("aria-pressed"));
        assert!(PAGE.contains("localStorage.setItem('theme', next)"));
        // Explicit theme override beats OS preference.
        assert!(PAGE.contains(":root[data-theme=\"dark\"]"));
        assert!(PAGE.contains(":root[data-theme=\"light\"]"));
    }

    #[test]
    fn layout_uses_responsive_grid_and_flexbox() {
        assert!(PAGE.contains("display: grid"));
        assert!(PAGE.contains("repeat(auto-fit, minmax(16rem, 1fr))"));
        assert!(PAGE.contains("display: flex"));
        assert!(PAGE.contains("flex-wrap: wrap"));
    }
}
