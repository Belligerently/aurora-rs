//! The network: joining Wi-Fi, HTTP and HTTPS, downloads, and TCP and UDP sockets.

use crate::{Error, Result, String, Vec, c_call, c_text, format, from_c, sys};
use core::ffi::{c_int, c_void};

fn error(otherwise: &str) -> Error {
    Error::from_c(unsafe { sys::net_error() }, otherwise)
}

/// Whether the console has Wi-Fi to use.
pub fn available() -> bool {
    unsafe { sys::net_available() }
}

/// Joins the saved network, unless the console is on it already.
pub fn connect() -> Result<()> {
    if unsafe { sys::net_connect() } { Ok(()) } else { Err(error("cannot join the network")) }
}

struct WaitFn(core::cell::Cell<Option<fn(u32)>>);
// Apps run on one core with interrupts masked.
unsafe impl Sync for WaitFn {}
static ON_WAIT: WaitFn = WaitFn(core::cell::Cell::new(None));

extern "C" fn wait_trampoline(ms: u32) {
    if let Some(f) = ON_WAIT.0.get() {
        f(ms)
    }
}

/// Called about ten times a second while a network call waits (joining
/// Wi-Fi takes about 25 seconds the first time), with the milliseconds waited
/// so far. It may draw and `present()`, and read the buttons with `scan()`,
/// but not use the network or play sounds. None: the screens keep their last
/// frame meanwhile.
pub fn on_wait(f: Option<fn(u32)>) {
    ON_WAIT.0.set(f);
    unsafe { sys::net_on_wait(f.map(|_| wait_trampoline as extern "C" fn(u32))) }
}

/// Asks the Wi-Fi chip whether the link is still up.
pub fn connected() -> bool {
    unsafe { sys::net_connected() }
}

/// The console's address, such as "192.168.1.20", or None when not connected.
pub fn address() -> Option<String> {
    Some(from_c(unsafe { sys::net_address() })).filter(|a| !a.is_empty())
}

/// A host name to its address in text, such as "93.184.215.14".
pub fn resolve(host: &str) -> Result<String> {
    let h = c_text(host);
    let mut ip = [0u8; 16];
    if unsafe { sys::net_resolve(h.as_ptr().cast(), ip.as_mut_ptr().cast()) } {
        Ok(from_c(ip.as_ptr().cast()))
    } else {
        Err(error(&format!("cannot find {host}")))
    }
}

/// One ping: the round trip in milliseconds.
pub fn ping(host: &str) -> Result<u32> {
    let h = c_text(host);
    match unsafe { sys::net_ping(h.as_ptr().cast()) } {
        n if n >= 0 => Ok(n as u32),
        _ => Err(error(&format!("{host} did not answer"))),
    }
}

/// An HTTP reply.
#[derive(Clone, Debug)]
pub struct Response {
    /// 200, 404, ...: whatever the server answered.
    pub status: u16,
    /// The status line and headers, "\r\n" between lines.
    pub headers: String,
    pub body: Vec<u8>,
}

impl Response {
    fn take(r: *mut sys::HttpResponse, what: &str) -> Result<Response> {
        if r.is_null() {
            return Err(error(&format!("no reply from {what}")));
        }
        let out = unsafe {
            let r = &*r;
            Response {
                status: r.status as u16,
                headers: from_c(r.headers),
                body: if r.body.is_null() { Vec::new() } else { core::slice::from_raw_parts(r.body as *const u8, r.length).to_vec() },
            }
        };
        unsafe { sys::http_free(r) };
        Ok(out)
    }
    /// A header's value; `name` without the colon, in any case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.split("\r\n").skip(1).find_map(|l| {
            let (n, v) = l.split_once(':')?;
            n.trim().eq_ignore_ascii_case(name).then(|| v.trim())
        })
    }
    /// The body as text (anything that isn't UTF-8 becomes U+FFFD).
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// GETs an http:// or https:// address, following up to five redirects. The
/// reply must fit in 1020 KB; use [`download`] for bigger files.
pub fn get(url: &str) -> Result<Response> {
    let u = c_text(url);
    Response::take(unsafe { sys::http_get(u.as_ptr().cast()) }, url)
}

/// POSTs `body`; `content_type` None sends a form ("application/x-www-form-urlencoded").
pub fn post(url: &str, content_type: Option<&str>, body: &[u8]) -> Result<Response> {
    let (u, ct) = (c_text(url), content_type.map(c_text));
    let ct = ct.as_ref().map_or(core::ptr::null(), |c| c.as_ptr().cast());
    Response::take(unsafe { sys::http_post(u.as_ptr().cast(), ct, body.as_ptr().cast(), body.len()) }, url)
}

/// Any method. `headers` are extra lines, each ended with "\r\n", such as
/// "Authorization: Bearer x\r\n". The request must fit in 2 KB.
pub fn request(method: &str, url: &str, headers: &str, body: &[u8]) -> Result<Response> {
    let (m, u, h) = (c_text(method), c_text(url), c_text(headers));
    Response::take(
        unsafe { sys::http_request(m.as_ptr().cast(), u.as_ptr().cast(), h.as_ptr().cast(), body.as_ptr().cast(), body.len()) },
        url,
    )
}

type ProgressFn = fn(usize, usize);
struct Progress(core::cell::Cell<Option<ProgressFn>>);
// Apps run on one core with interrupts masked.
unsafe impl Sync for Progress {}
static PROGRESS: Progress = Progress(core::cell::Cell::new(None));

extern "C" fn progress_trampoline(done: usize, total: usize) {
    if let Some(f) = PROGRESS.0.get() {
        f(done, total)
    }
}

/// Saves what `url` gives to `path`, of any size. `progress(done, total)` is
/// called after each piece (total 0 while unknown) and may draw and `present()`.
pub fn download(url: &str, path: &str, progress: Option<fn(usize, usize)>) -> Result<()> {
    let (u, p) = (c_text(url), c_text(path));
    PROGRESS.0.set(progress);
    let ok = unsafe { sys::http_download(u.as_ptr().cast(), p.as_ptr().cast(), progress.map(|_| progress_trampoline as extern "C" fn(usize, usize))) };
    PROGRESS.0.set(None);
    if ok { Ok(()) } else { Err(error(&format!("cannot download {url}"))) }
}

/// `text` percent-encoded for a query or a form: "a b&c" becomes "a%20b%26c".
pub fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Where a [`Stream`] is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StreamState {
    Waiting,
    /// The body is arriving: `read` it.
    Body,
    Done,
}

/// A large reply fetched a piece at a time while the app goes on drawing.
/// One at a time; closed when dropped.
pub struct Stream(());

impl Stream {
    /// Starts a GET. `headers`: extra lines, each ended with "\r\n".
    pub fn get(url: &str, headers: &str) -> Result<Stream> {
        let (u, h) = (c_text(url), c_text(headers));
        if unsafe { sys::http_stream_get(u.as_ptr().cast(), h.as_ptr().cast()) } {
            Ok(Stream(()))
        } else {
            Err(error(&format!("cannot fetch {url}")))
        }
    }
    /// Where it is; call once a frame. Never waits.
    pub fn poll(&mut self) -> Result<StreamState> {
        match unsafe { sys::http_stream_poll() } {
            sys::HTTP_STREAM_BODY => Ok(StreamState::Body),
            sys::HTTP_STREAM_DONE => Ok(StreamState::Done),
            sys::HTTP_STREAM_FAILED => Err(error("the download failed")),
            _ => Ok(StreamState::Waiting),
        }
    }
    /// Copies what has arrived into `buf`.
    pub fn read(&mut self, buf: &mut [u8]) -> usize {
        unsafe { sys::http_stream_read(buf.as_mut_ptr().cast(), buf.len()) }
    }
    pub fn status(&self) -> u16 {
        unsafe { sys::http_stream_status() as u16 }
    }
    /// The body's length, when the server said.
    pub fn content_length(&self) -> Option<usize> {
        Some(unsafe { sys::http_stream_length() }).filter(|&n| n > 0)
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        unsafe { sys::http_stream_close() }
    }
}

// ---- Sockets ----

fn sockaddr(host: &str, port: u16) -> Result<sys::sockaddr_in> {
    let ip = resolve(host)?;
    let mut a = [0u8; 4];
    let mut parts = ip.split('.').map(|p| p.parse::<u8>());
    for b in a.iter_mut() {
        *b = parts.next().and_then(|p| p.ok()).ok_or_else(|| Error(format!("bad address {ip}")))?;
    }
    Ok(sys::sockaddr_in { sin_family: sys::AF_INET as u16, sin_port: port.to_be(), sin_addr: u32::from_ne_bytes(a), sin_zero: [0; 8] })
}

fn ip_text(a: &sys::sockaddr_in) -> (String, u16) {
    let b = a.sin_addr.to_ne_bytes();
    (format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3]), u16::from_be(a.sin_port))
}

const ADDR_LEN: u32 = core::mem::size_of::<sys::sockaddr_in>() as u32;

struct Fd(c_int);

impl Fd {
    fn new(kind: c_int) -> Result<Fd> {
        c_call(|| "cannot make a socket".into(), || {
            let fd = unsafe { sys::socket(sys::AF_INET, kind, 0) };
            (fd >= 0).then_some(Fd(fd))
        })
    }
    fn timeout(&self, name: c_int, ms: Option<u32>) -> Result<()> {
        let ms = ms.unwrap_or(0);
        let tv = sys::timeval { tv_sec: (ms / 1000) as i64, tv_usec: (ms % 1000 * 1000) as _ };
        let len = core::mem::size_of::<sys::timeval>() as u32;
        c_call(|| "cannot set the timeout".into(), || {
            (unsafe { sys::setsockopt(self.0, sys::SOL_SOCKET, name, (&tv as *const sys::timeval).cast(), len) } == 0).then_some(())
        })
    }
}

impl Fd {
    fn nonblocking(&self, what: &str, f: impl FnOnce(c_int) -> isize) -> Result<Option<usize>> {
        unsafe { *sys::__errno() = 0 };
        let n = f(self.0);
        if n >= 0 {
            return Ok(Some(n as usize));
        }
        match unsafe { *sys::__errno() } {
            sys::EAGAIN => Ok(None),
            0 => Err(Error(what.into())),
            e => Err(Error(format!("{what}: {}", from_c(unsafe { sys::strerror(e) })))),
        }
    }
}

impl Drop for Fd {
    fn drop(&mut self) {
        unsafe { sys::close(self.0) };
    }
}

/// A TCP connection. AuroraOS gives an app one TCP connection at a time
/// (a listening socket counts as it). Closed when dropped.
pub struct TcpStream(Fd);

impl TcpStream {
    pub fn connect(host: &str, port: u16) -> Result<TcpStream> {
        let addr = sockaddr(host, port)?;
        let fd = Fd::new(sys::SOCK_STREAM)?;
        c_call(|| format!("cannot connect to {host}:{port}"), || (unsafe { sys::connect(fd.0, &addr, ADDR_LEN) } == 0).then_some(()))?;
        Ok(TcpStream(fd))
    }
    /// Reads what has arrived, waiting for some; 0 once the other side has closed.
    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        c_call(|| "cannot read from the connection".into(), || {
            let n = unsafe { sys::recv(self.0.0, buf.as_mut_ptr() as *mut c_void, buf.len(), 0) };
            (n >= 0).then_some(n as usize)
        })
    }
    /// Reads what has arrived without waiting: None when nothing has yet,
    /// Some(0) once the other side has closed.
    pub fn try_read(&mut self, buf: &mut [u8]) -> Result<Option<usize>> {
        self.0.nonblocking("cannot read from the connection", |fd| unsafe {
            sys::recv(fd, buf.as_mut_ptr() as *mut c_void, buf.len(), sys::MSG_DONTWAIT)
        })
    }
    /// Sends what fits in the send buffer now: None when it is full.
    pub fn try_write(&mut self, data: &[u8]) -> Result<Option<usize>> {
        self.0.nonblocking("cannot send on the connection", |fd| unsafe {
            sys::send(fd, data.as_ptr() as *const c_void, data.len(), sys::MSG_DONTWAIT)
        })
    }
    pub fn write_all(&mut self, mut data: &[u8]) -> Result<()> {
        while !data.is_empty() {
            let n = c_call(|| "cannot send on the connection".into(), || {
                let n = unsafe { sys::send(self.0.0, data.as_ptr() as *const c_void, data.len(), 0) };
                (n > 0).then_some(n as usize)
            })?;
            data = &data[n..];
        }
        Ok(())
    }
    /// How long `read` waits before failing; None waits for ever.
    pub fn set_read_timeout(&self, ms: Option<u32>) -> Result<()> {
        self.0.timeout(sys::SO_RCVTIMEO, ms)
    }
    pub fn set_write_timeout(&self, ms: Option<u32>) -> Result<()> {
        self.0.timeout(sys::SO_SNDTIMEO, ms)
    }
    /// Drops the connection at once with a reset, discarding what is still on
    /// its way. Dropping it closes it politely instead, which can make the next
    /// `connect` wait up to 4 seconds while a server is still sending.
    pub fn abort(self) {
        let l = sys::linger { l_onoff: 1, l_linger: 0 };
        let len = core::mem::size_of::<sys::linger>() as u32;
        unsafe { sys::setsockopt(self.0.0, sys::SOL_SOCKET, sys::SO_LINGER, (&l as *const sys::linger).cast(), len) };
    }
    /// Ends the connection both ways now, before it is dropped.
    pub fn shutdown(&self) {
        unsafe { sys::shutdown(self.0.0, sys::SHUT_RDWR) };
    }
}

/// A port that waits for connections, for a server.
///
/// AuroraOS gives an app one TCP connection at a time, so a listener takes
/// one client at a time too: while an accepted [`TcpStream`] is open nobody
/// else can connect, and the listener waits again once it is dropped. The
/// port stays the app's in between. Closed when dropped.
///
/// ```no_run
/// let server = aurora::net::TcpListener::bind(2222)?;
/// aurora::app_loop(|| {
///     if let Ok(Some((mut client, from))) = server.try_accept() {
///         aurora::println!("{from} connected");
///         client.write_all(b"hello\n").ok();
///     }
///     true
/// });
/// # Ok::<(), aurora::Error>(())
/// ```
pub struct TcpListener {
    fd: Fd,
    port: u16,
}

impl TcpListener {
    /// Starts listening on `port`. Joins Wi-Fi first if the console is not
    /// on it yet. Needs ARM11 core 127 or later.
    pub fn bind(port: u16) -> Result<TcpListener> {
        let fd = Fd::new(sys::SOCK_STREAM)?;
        let addr = sys::sockaddr_in { sin_family: sys::AF_INET as u16, sin_port: port.to_be(), sin_addr: 0, sin_zero: [0; 8] };
        c_call(|| format!("cannot listen on port {port}"), || {
            (unsafe { sys::bind(fd.0, &addr, ADDR_LEN) } == 0 && unsafe { sys::listen(fd.0, 1) } == 0).then_some(())
        })?;
        Ok(TcpListener { fd, port })
    }
    /// The port it listens on.
    pub fn port(&self) -> u16 {
        self.port
    }
    /// Waits for the next client and returns its connection and address.
    /// The screens, sound and touch keep working meanwhile, and HOME still
    /// leaves the app.
    pub fn accept(&self) -> Result<(TcpStream, String)> {
        loop {
            match self.take() {
                Err(e) if e == sys::ECONNABORTED => continue,
                r => return r.map_err(|e| Error(format!("no connection came: {}", from_c(unsafe { sys::strerror(e) })))),
            }
        }
    }
    /// The next client if one has connected, without waiting: None when
    /// nobody has, or while an accepted connection is still open.
    pub fn try_accept(&self) -> Result<Option<(TcpStream, String)>> {
        let flags = unsafe { sys::fcntl(self.fd.0, sys::F_GETFL) };
        unsafe { sys::fcntl(self.fd.0, sys::F_SETFL, flags | sys::O_NONBLOCK) };
        let r = self.take();
        unsafe { sys::fcntl(self.fd.0, sys::F_SETFL, flags & !sys::O_NONBLOCK) };
        match r {
            Ok(c) => Ok(Some(c)),
            Err(sys::EAGAIN | sys::ECONNABORTED) => Ok(None),
            Err(e) => Err(Error(format!("cannot take the connection: {}", from_c(unsafe { sys::strerror(e) })))),
        }
    }
    fn take(&self) -> core::result::Result<(TcpStream, String), c_int> {
        let mut peer = sys::sockaddr_in { sin_family: 0, sin_port: 0, sin_addr: 0, sin_zero: [0; 8] };
        let mut len = ADDR_LEN;
        unsafe { *sys::__errno() = 0 };
        let c = unsafe { sys::accept(self.fd.0, &mut peer, &mut len) };
        if c < 0 {
            return Err(unsafe { *sys::__errno() });
        }
        Ok((TcpStream(Fd(c)), ip_text(&peer).0))
    }
}

/// Waits for one connection on `port` and returns it, then stops
/// listening. [`TcpListener`] keeps the port for more.
pub fn accept_one(port: u16) -> Result<(TcpStream, String)> {
    TcpListener::bind(port)?.accept()
}

/// A UDP socket. One UDP port at a time. Closed when dropped.
pub struct UdpSocket(Fd);

impl UdpSocket {
    /// Listens on `port` (0: any free port).
    pub fn bind(port: u16) -> Result<UdpSocket> {
        let fd = Fd::new(sys::SOCK_DGRAM)?;
        let addr = sys::sockaddr_in { sin_family: sys::AF_INET as u16, sin_port: port.to_be(), sin_addr: 0, sin_zero: [0; 8] };
        c_call(|| format!("cannot use UDP port {port}"), || (unsafe { sys::bind(fd.0, &addr, ADDR_LEN) } == 0).then_some(()))?;
        Ok(UdpSocket(fd))
    }
    pub fn send_to(&self, data: &[u8], host: &str, port: u16) -> Result<()> {
        let addr = sockaddr(host, port)?;
        c_call(|| format!("cannot send to {host}:{port}"), || {
            (unsafe { sys::sendto(self.0.0, data.as_ptr() as *const c_void, data.len(), 0, &addr, ADDR_LEN) } >= 0).then_some(())
        })
    }
    /// Waits for a packet; returns its length and who sent it.
    pub fn recv_from(&self, buf: &mut [u8]) -> Result<(usize, String, u16)> {
        let mut from = sys::sockaddr_in { sin_family: 0, sin_port: 0, sin_addr: 0, sin_zero: [0; 8] };
        let mut len = ADDR_LEN;
        let n = c_call(|| "cannot receive".into(), || {
            let n = unsafe { sys::recvfrom(self.0.0, buf.as_mut_ptr() as *mut c_void, buf.len(), 0, &mut from, &mut len) };
            (n >= 0).then_some(n as usize)
        })?;
        let (ip, port) = ip_text(&from);
        Ok((n, ip, port))
    }
    /// How long `recv_from` waits before failing; None waits for ever.
    pub fn set_read_timeout(&self, ms: Option<u32>) -> Result<()> {
        self.0.timeout(sys::SO_RCVTIMEO, ms)
    }
}

