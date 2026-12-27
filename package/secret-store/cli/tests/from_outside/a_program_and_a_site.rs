//! What:
//! A pretend site,
//! a program that talks to it,
//! and the service in between.
//! Why:
//! The tests of the service need all three,
//! with real encryption and real connections.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Trial { static start(rules: string): Promise<Trial>; }
//! ```

/// What:
/// A type that has no values.
/// Why:
/// The pretend site always answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The type `never`.
/// ```
use std::convert::Infallible;

/// What:
/// Addresses of connections and sockets for single packets.
/// Why:
/// The service listens at addresses that Linux picks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AddressInfo } from 'node:net';
/// ```
use std::net::{
    SocketAddr,
    UdpSocket,
};

/// What:
/// Sharing between tasks.
/// Why:
/// The site counts what arrives while the test looks at the number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript runs on one thread.
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicUsize,
        Ordering,
    },
};

/// What:
/// Texts that come in pieces.
/// Why:
/// The pretend site sends back what it gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: ReadableStream.
/// ```
use http_body_util::{
    BodyExt,
    Full,
    combinators::BoxBody,
};

/// What:
/// Parts of `hyper`.
/// Why:
/// Both the site and the program speak through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Request and Response.
/// ```
use hyper::{
    Request,
    Response,
    StatusCode,
    body::{
        Bytes,
        Incoming,
    },
    header::AUTHORIZATION,
    service::service_fn,
};

/// What:
/// What fits `hyper` to `tokio`,
/// and a server for HTTP/1.1 and HTTP/2.
/// Why:
/// The pretend site takes both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSecureServer } from 'node:http2';
/// ```
use hyper_util::{
    rt::{
        TokioExecutor,
        TokioIo,
    },
    server::conn::auto,
};

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Every test has files of its own,
/// and they are in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The parts of the service.
/// Why:
/// The tests put it together as the program does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { newAuthority, SiteCertificates /* ... */ } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::{
    certificates_for_sites::the_authority::{
        AuthorityText,
        SiteCertificates,
        new_authority,
    },
    keeping_secrets_in_files::{
        app_passwords::FolderOfAppPasswords,
        master_keys::MasterKeys,
        names_of_secrets::SecretName,
        one_file_for_each_secret::FolderOfSecrets,
        the_key::TheKey,
    },
    making_stand_ins::{
        programs_that_are_running::RunningProgram,
        stand_ins::StandIns,
    },
    passing_requests_on::{
        how_busy_it_is::Work,
        http3_connections,
        terminals_that_are_open::OpenTerminals,
        the_go_between::answer_connection,
        the_outside::Outside,
        what_the_service_holds::Held,
    },
    reading_the_rules::rules_on_disk::RulesOnDisk,
};

/// What:
/// Certificates that the other side is checked with.
/// Why:
/// The program and the service trust different authorities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSecureContext } from 'node:tls';
/// ```
use rustls::{
    ClientConfig,
    RootCertStore,
    crypto::aws_lc_rs,
    pki_types::{
        CertificateDer,
        ServerName,
        pem::PemObject,
    },
};

/// What:
/// Network connections.
/// Why:
/// Everything here goes through real ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect, createServer } from 'node:net';
/// ```
use tokio::{
    io::{
        AsyncReadExt,
        AsyncWriteExt,
    },
    net::{
        TcpListener,
        TcpStream,
    },
};

/// What:
/// Both sides of a secure connection.
/// Why:
/// The site is one side and the program the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TLSSocket } from 'node:tls';
/// ```
use tokio_rustls::{
    TlsAcceptor,
    TlsConnector,
    client::TlsStream,
};

/// The real value of the only secret.
pub const REAL: &str = "real-value";

/// What:
/// The three together.
/// Why:
/// A test starts them and then plays the program.
pub struct Trial {
    /// Where the service takes connections.
    pub go_between: SocketAddr,
    /// Where the service takes packets of HTTP/3.
    pub for_http3: SocketAddr,
    /// The authority of the service.
    pub ours: AuthorityText,
    /// The authority of the pretend sites.
    pub theirs: AuthorityText,
    /// The site `localhost`,
    /// which most rules name.
    pub listed: Site,
    /// The site `127.0.0.1`,
    /// which no rule names.
    pub unlisted: Site,
    /// The stand-in for the only secret.
    pub stand_in: String,
}

/// What:
/// One pretend site.
/// Why:
/// The number says whether anything arrived at all.
pub struct Site {
    /// Its name and port as in an address.
    pub authority: String,
    /// How many connections were made to it.
    pub connections: Arc<AtomicUsize>,
    /// How many requests it got.
    pub requests: Arc<AtomicUsize>,
}

/// Starting the three and connecting to them.
impl Trial {
    /// What:
    /// Starts two sites and a service with these rules.
    /// `PORT` in them stands for nothing special,
    /// and the only secret is called `KEY`.
    /// Why:
    /// Each test has its own,
    /// so they can run at the same time.
    pub async fn start(rules: &str) -> Trial {
        let ours: AuthorityText = new_authority().expect("can be made");
        let theirs: AuthorityText = new_authority().expect("can be made");
        let listed: Site = Site::start("localhost", &theirs).await;
        let unlisted: Site = Site::start("127.0.0.1", &theirs).await;
        let folder = fixture("passing-on");
        std::fs::write(folder.join("rules.jsonc"), rules).expect("writes");
        let key: TheKey = TheKey::new_random();
        let name: SecretName = SecretName::from_text("KEY").expect("is a name");
        let secrets: FolderOfSecrets = FolderOfSecrets::at(folder.clone());
        secrets
            .set(&name, REAL.as_bytes(), &key.for_writing())
            .expect("sets");
        let stand_ins: StandIns = StandIns::new(&key, "today");
        let program: RunningProgram = RunningProgram::look_up(std::process::id())
            .expect("can look")
            .expect("is there");
        let stand_in: String = stand_ins.make(&name, &program);
        let held: Arc<Held> = Arc::new(Held {
            rules: RulesOnDisk::new(folder.join("rules.jsonc"), String::from("/home/you")),
            stand_ins,
            secrets,
            app_passwords: FolderOfAppPasswords::at(folder.clone()),
            keys: MasterKeys::only(key),
            certificates: SiteCertificates::from_text(&ours.certificate, &ours.key)
                .expect("can be read"),
            outside: Outside::trusting(trusting(&theirs)).expect("can be used"),
            work: Arc::new(Work::default()),
            terminals: Arc::new(OpenTerminals::default()),
        });
        let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("can listen");
        let go_between: SocketAddr = listener.local_addr().expect("has an address");
        let packets: UdpSocket = UdpSocket::bind("127.0.0.1:0").expect("can listen");
        packets.set_nonblocking(true).expect("can be set");
        let for_http3: SocketAddr = packets.local_addr().expect("has an address");
        tokio::spawn(http3_connections::listen(Arc::clone(&held), packets));
        tokio::spawn(async move {
            while let Ok((connection, _)) = listener.accept().await {
                tokio::spawn(answer_connection(Arc::clone(&held), connection));
            }
        });
        return Trial {
            go_between,
            for_http3,
            ours,
            theirs,
            listed,
            unlisted,
            stand_in,
        };
    }

    /// What:
    /// Opens a secure connection to a site through the service,
    /// as a program with a go-between in its settings does.
    /// `trusted` is the authority that the program knows.
    /// Why:
    /// Whether this works tells who is at the other end.
    pub async fn connect(
        &self,
        authority: &str,
        trusted: &AuthorityText,
        version: &[u8],
    ) -> Result<TlsStream<TcpStream>, String> {
        let mut connection: TcpStream = TcpStream::connect(self.go_between)
            .await
            .expect("the service is there");
        let request: String = format!("CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\n\r\n");
        connection
            .write_all(request.as_bytes())
            .await
            .expect("can be sent");
        let mut answer: Vec<u8> = Vec::new();
        while !answer.ends_with(b"\r\n\r\n") {
            answer.push(connection.read_u8().await.expect("an answer comes"));
        }
        let head: String = String::from_utf8_lossy(&answer).into_owned();
        if !head.starts_with("HTTP/1.1 200") {
            return Err(head);
        }
        let mut settings: ClientConfig = client_settings(trusted);
        settings.alpn_protocols.push(version.to_vec());
        let name: &str = authority.split(':').next().expect("has a name");
        let server: ServerName<'static> = ServerName::try_from(name.to_owned()).expect("is a name");
        return TlsConnector::from(Arc::new(settings))
            .connect(server, connection)
            .await
            .map_err(|problem| return problem.to_string());
    }
}

/// Starting one pretend site.
impl Site {
    /// What:
    /// Starts a site with this name on this computer.
    /// Why:
    /// Both names lead to this computer without any settings.
    async fn start(
        name: &str,
        authority: &AuthorityText,
    ) -> Site {
        let certificates: SiteCertificates =
            SiteCertificates::from_text(&authority.certificate, &authority.key)
                .expect("can be read");
        let settings = certificates
            .settings_for(name, &[b"h2", b"http/1.1"])
            .expect("can be used");
        let secure: TlsAcceptor = TlsAcceptor::from(Arc::new(settings));
        // Some computers find `localhost` under the newer kind of address first,
        // and nobody listens there,
        // so the program then tries this one.
        let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("can listen");
        let port: u16 = listener.local_addr().expect("has an address").port();
        let connections: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let counting_connections: Arc<AtomicUsize> = Arc::clone(&connections);
        let requests: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let counting: Arc<AtomicUsize> = Arc::clone(&requests);
        tokio::spawn(async move {
            while let Ok((connection, _)) = listener.accept().await {
                counting_connections.fetch_add(1, Ordering::SeqCst);
                tokio::spawn(serve(secure.clone(), connection, Arc::clone(&counting)));
            }
        });
        return Site {
            authority: format!("{name}:{port}"),
            connections,
            requests,
        };
    }
}

/// What:
/// Answers the requests on one connection.
/// Why:
/// A program that breaks off is a part of some tests,
/// so failures are passed over here.
async fn serve(
    secure: TlsAcceptor,
    connection: TcpStream,
    requests: Arc<AtomicUsize>,
) {
    let Ok(stream) = secure.accept(connection).await else {
        return;
    };
    let answering = service_fn(move |request: Request<Incoming>| {
        requests.fetch_add(1, Ordering::SeqCst);
        return answer(request);
    });
    let _ended = auto::Builder::new(TokioExecutor::new())
        .serve_connection_with_upgrades(TokioIo::new(stream), answering)
        .await;
}

/// What:
/// What the pretend site answers.
/// `/echo` sends the text back piece by piece,
/// `/socket` turns into a connection that sends everything back,
/// and everything else tells the address,
/// the version and the key it got.
/// Why:
/// The tests see from that what really arrived.
async fn answer(
    mut request: Request<Incoming>
) -> Result<Response<BoxBody<Bytes, hyper::Error>>, Infallible> {
    let key: String = match request.headers().get(AUTHORIZATION) {
        Some(value) => String::from_utf8_lossy(value.as_bytes()).into_owned(),
        None => String::from("no key"),
    };
    if request.uri().path() == "/echo" {
        return Ok(Response::new(request.into_body().boxed()));
    }
    if request.uri().path() == "/socket" && key == format!("Bearer {REAL}") {
        let becoming = hyper::upgrade::on(&mut request);
        tokio::spawn(async move {
            let mut socket = TokioIo::new(becoming.await.expect("turns into a connection"));
            let mut byte: [u8; 1] = [0];
            while socket.read_exact(&mut byte).await.is_ok() {
                socket.write_all(&byte).await.expect("can be sent");
            }
        });
        let mut switching = Response::new(whole(""));
        *switching.status_mut() = StatusCode::SWITCHING_PROTOCOLS;
        switching
            .headers_mut()
            .insert("connection", "upgrade".parse().expect("is a header"));
        switching
            .headers_mut()
            .insert("upgrade", "websocket".parse().expect("is a header"));
        return Ok(switching);
    }
    let text: String = format!(
        "{} {:?} {key}",
        request
            .uri()
            .path_and_query()
            .map_or("", |path| return path.as_str()),
        request.version()
    );
    return Ok(Response::new(whole(&text)));
}

/// What:
/// A complete text as an answer.
/// Why:
/// It has to fit the type of an echoed text.
fn whole(text: &str) -> BoxBody<Bytes, hyper::Error> {
    return Full::new(Bytes::from(text.to_owned()))
        .map_err(|never: Infallible| match never {})
        .boxed();
}

/// What:
/// A list with one authority in it.
/// Why:
/// Nothing that this computer trusts plays a part in the tests.
pub fn trusting(authority: &AuthorityText) -> RootCertStore {
    let mut roots: RootCertStore = RootCertStore::empty();
    let certificate =
        CertificateDer::from_pem_slice(authority.certificate.as_bytes()).expect("is a certificate");
    roots.add(certificate).expect("is an authority");
    return roots;
}

/// What:
/// The settings of a program that trusts one authority.
/// Why:
/// They are the same for all versions but for the list of versions.
pub fn client_settings(authority: &AuthorityText) -> ClientConfig {
    return ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .expect("has versions")
        .with_root_certificates(trusting(authority))
        .with_no_client_auth();
}
