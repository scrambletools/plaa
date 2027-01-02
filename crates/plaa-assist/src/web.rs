use reqwest::redirect::{Action, Attempt, Policy};
use rig_reqwest::ReqwestClient;
use std::sync::OnceLock;

pub const HTTPS_ONLY: bool = cfg!(target_os = "android");

const REDIRECTS: usize = 10;

/// Another server would get the chat, and the key in some providers' headers.
fn same_server(attempt: Attempt) -> Action {
    let to = attempt.url();
    let stays = attempt.previous().last().is_some_and(|from| {
        from.host_str() == to.host_str()
            && (to.scheme() == "https"
                || to.scheme() == from.scheme()
                    && to.port_or_known_default() == from.port_or_known_default())
    });
    if !stays || attempt.previous().len() > REDIRECTS {
        return attempt.error("the server redirects to another one");
    }
    attempt.follow()
}

#[cfg(any(test, target_os = "android"))]
fn authorities() -> Vec<reqwest::Certificate> {
    std::env::var_os("SSL_CERT_FILE")
        .and_then(|bundle| std::fs::read(bundle).ok())
        .and_then(|bundle| reqwest::Certificate::from_pem_bundle(&bundle).ok())
        .unwrap_or_default()
}

// reqwest's usual verifier needs a Java part on Android and panics without it.
#[cfg(any(test, target_os = "android"))]
macro_rules! secure {
    ($builder:expr) => {
        $builder
            .https_only(true)
            .tls_certs_only($crate::web::authorities())
    };
}

macro_rules! guarded {
    ($builder:expr) => {{
        let builder = $builder.redirect(Policy::custom(same_server));
        #[cfg(target_os = "android")]
        let builder = secure!(builder);
        builder
    }};
}

pub fn client() -> ReqwestClient {
    static CLIENT: OnceLock<ReqwestClient> = OnceLock::new();
    CLIENT
        .get_or_init(|| match guarded!(reqwest::Client::builder()).build() {
            Ok(client) => client.into(),
            Err(error) => {
                eprintln!("plaa: the assistant's connection: {error}");
                spare()
            }
        })
        .clone()
}

/// Fails to build the same way, and reports it with each request.
#[cfg(not(target_os = "android"))]
fn spare() -> ReqwestClient {
    ReqwestClient::default()
}

#[cfg(target_os = "android")]
fn spare() -> ReqwestClient {
    reqwest::Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .build()
        .expect("a client without certificates builds")
        .into()
}

pub fn blocking() -> reqwest::blocking::ClientBuilder {
    guarded!(reqwest::blocking::Client::builder())
}

#[cfg(test)]
mod tests {
    use crate::{Event, ModelChoice, Problem, Provider};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::time::Duration;

    const PROVIDERS: [Provider; 5] = [
        Provider::Anthropic,
        Provider::OpenAi,
        Provider::Gemini,
        Provider::Ollama,
        Provider::OpenAiCompatible,
    ];

    /// A server that gives each request `reply`, and the requests it got.
    fn serve(reply: impl Fn(&str) -> String + Send + 'static) -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let (say, said) = mpsc::channel();
        std::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                let mut stream = BufReader::new(stream);
                let (mut head, mut length) = (String::new(), 0);
                loop {
                    let mut line = String::new();
                    if stream.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                        break;
                    }
                    let line = line.to_lowercase();
                    if let Some(size) = line.strip_prefix("content-length:") {
                        length = size.trim().parse().unwrap();
                    }
                    head += &line;
                }
                let mut body = vec![0; length];
                let _ = stream.read_exact(&mut body);
                let path = head.split(' ').nth(1).unwrap_or_default().to_owned();
                let _ = say.send(head + &String::from_utf8_lossy(&body));
                let _ = stream.get_mut().write_all(reply(&path).as_bytes());
            }
        });
        (address, said)
    }

    fn answer(status: &str, header: &str) -> String {
        format!("HTTP/1.1 {status}\r\nconnection: close\r\n{header}content-length: 0\r\n\r\n")
    }

    fn sends_to(place: &str) -> String {
        answer("307 Temporary Redirect", &format!("location: {place}\r\n"))
    }

    fn ask(address: &str) -> reqwest::Result<reqwest::blocking::Response> {
        let builder = reqwest::blocking::Client::builder();
        let client = builder.redirect(super::Policy::custom(super::same_server));
        let asked = client.build().unwrap().post(address);
        asked.header("x-api-key", "secret").body("words").send()
    }

    #[test]
    fn a_server_redirects_to_itself() {
        let (address, asked) = serve(|path| match path {
            "/new" => answer("200 OK", ""),
            _ => sends_to("/new"),
        });
        assert!(ask(&address).unwrap().status().is_success());
        let second = asked.iter().nth(1).unwrap();
        assert!(second.contains("x-api-key: secret") && second.ends_with("words"));

        let (round, asked) = serve(|_| sends_to("/"));
        assert!(ask(&round).unwrap_err().is_redirect());
        assert_eq!(asked.try_iter().count(), super::REDIRECTS + 1);
    }

    #[test]
    fn a_server_redirects_to_its_https_address() {
        let secure = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = secure.local_addr().unwrap().port();
        let (reached, was_reached) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = secure.accept();
            let _ = reached.send(());
        });
        let (first, _) = serve(move |_| sends_to(&format!("https://127.0.0.1:{port}/")));
        assert!(!ask(&first).unwrap_err().is_redirect());
        assert!(was_reached.recv_timeout(Duration::from_secs(5)).is_ok());

        let (first, _) = serve(move |_| sends_to(&format!("https://localhost:{port}/")));
        assert!(ask(&first).unwrap_err().is_redirect());
    }

    #[test]
    fn neither_chats_nor_keys_reach_another_server() {
        let (other, leaked) = serve(|_| answer("200 OK", ""));
        for provider in PROVIDERS {
            let other = other.clone();
            let (first, asked) = serve(move |path| sends_to(&format!("{other}{path}")));
            assert!(crate::list(provider, Some("secret"), Some(&first)).is_err());
            assert_eq!(crate::find_server(provider, Some(&first)), None);

            let choice = ModelChoice {
                provider,
                model: "model".to_owned(),
                address: Some(first),
                context: None,
                vision: None,
            };
            assert!(crate::test(&choice, Some("secret")).is_err());
            let (say, said) = mpsc::channel();
            let chat = crate::Chat::start(
                choice,
                Some("secret".to_owned()),
                "instructions".to_owned(),
                Vec::new(),
                move |event| drop(say.send(event)),
            )
            .unwrap();
            chat.say("private words");
            let failed = std::iter::from_fn(|| said.recv_timeout(Duration::from_secs(20)).ok())
                .find(|event| matches!(event, Event::Failed(_)));
            assert!(matches!(failed, Some(Event::Failed(Problem::Unreachable))));
            if !super::HTTPS_ONLY {
                let asked: Vec<String> = asked.try_iter().collect();
                assert!(
                    asked
                        .iter()
                        .any(|request| request.contains("private words"))
                );
                let keyed = asked.iter().any(|request| request.contains("secret"));
                assert!(keyed || provider == Provider::Ollama);
            }
            assert!(leaked.try_recv().is_err(), "{provider:?}");
        }
    }

    #[test]
    #[ignore = "needs the network"]
    fn a_provider_answers() {
        let answer = crate::list(crate::Provider::Gemini, Some("no-such-key"), None);
        let problem = answer.unwrap_err();
        assert_ne!(problem, crate::Problem::Unreachable);
        println!("{problem:?}");
    }

    #[test]
    fn secure_clients_send_nothing_over_http() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 1024]);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n");
        });
        let secure = secure!(reqwest::blocking::Client::builder())
            .build()
            .unwrap();
        assert!(secure.get(&address).send().is_err());
        let usual = super::blocking().build().unwrap();
        assert_eq!(usual.get(&address).send().is_err(), super::HTTPS_ONLY);

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let secure = secure!(reqwest::Client::builder()).build().unwrap();
        assert!(runtime.block_on(secure.get(&address).send()).is_err());
    }
}
