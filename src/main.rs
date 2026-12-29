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
  section { margin: 2rem 0; }
  .card {
    background: var(--card);
    border-radius: 0.5rem;
    padding: 1rem 1.25rem;
    margin: 0.75rem 0;
  }
  a { color: var(--accent); }
  a:focus-visible, button:focus-visible {
    outline: 3px solid var(--accent);
    outline-offset: 2px;
  }
  footer { border-top: 1px solid var(--muted); font-size: 0.9rem; color: var(--muted); }
</style>
</head>
<body>
<a class="skip-link" href="#main-content">Skip to main content</a>
<header>
  <h1>Jay Kumar Patil</h1>
  <p class="tagline">Platform / Software Engineer — building reliable, human-friendly systems.</p>
</header>
<main id="main-content">
  <section aria-labelledby="about-heading">
    <h2 id="about-heading">About</h2>
    <p>I design and build distributed systems and developer tooling, with a focus on
       accessibility, performance, and clean architecture.</p>
  </section>
  <section aria-labelledby="work-heading">
    <h2 id="work-heading">Selected Work</h2>
    <article class="card">
      <h3>Rust std HTTP portfolio server</h3>
      <p>A zero-dependency Rust web server serving semantic, accessible HTML.</p>
    </article>
    <article class="card">
      <h3>Kubernetes deployment pipeline</h3>
      <p>Declarative dev/stage/prod environments with automated gates.</p>
    </article>
  </section>
</main>
<footer>
  <p>&copy; 2026 Jay Kumar Patil — served from a zero-dependency Rust binary.</p>
</footer>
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
            "<main id=\"main-content\">",
            "<footer>",
            "skip-link",
            "prefers-color-scheme: dark",
            "aria-labelledby",
        ] {
            assert!(PAGE.contains(needle), "page missing {needle}");
        }
    }
}
