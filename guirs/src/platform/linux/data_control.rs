//! The native Wayland clipboard over `zwlr_data_control_unstable_v1`, spoken by hand over a
//! connection of our own: no generated bindings for this protocol are linked, so its requests are
//! encoded and its events decoded as the wire format has them. The compositor offers the
//! protocol's manager as a global; without one, the clipboard falls back to the X11 selection in
//! the parent module, through `XWayland`.
//!
//! A background thread serves what we own and receives others' text, as with X11.

use std::collections::HashMap;
use std::io::{Read, Write as _};
use std::os::fd::{AsRawFd as _, FromRawFd as _, IntoRawFd as _, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// Longest wait for the compositor's answers and for an offer's data.
const TIMEOUT: Duration = Duration::from_millis(500);

/// Longest text taken from another program.
const MAX_BYTES: usize = 256 * 1024 * 1024;

/// The mime we prefer, and what any text offer falls back to.
const UTF8: &str = "text/plain;charset=utf-8";
const PLAIN: &str = "text/plain";

/// An argument of a Wayland message, as it goes on the wire.
#[derive(Debug, PartialEq, Clone)]
pub(super) enum Arg {
    /// A 32-bit integer, unsigned or not: the wire cannot tell.
    Uint(u32),
    /// A string, NUL-terminated on the wire and padded to a word.
    Str(String),
    /// An existing object by its id, or the absence of one as `0`.
    Object(u32),
    /// A new object with the id we picked for it.
    New(u32),
    /// A file descriptor, sent beside the message; `0` on the wire.
    Fd,
}

impl Arg {
    /// The number this argument carries, whatever it stands for.
    fn word(&self) -> Option<u32> {
        match self {
            Arg::Uint(n) | Arg::Object(n) | Arg::New(n) => Some(*n),
            _ => None,
        }
    }

    /// The text of this argument, if it is a string.
    fn text(&self) -> Option<&str> {
        match self {
            Arg::Str(text) => Some(text),
            _ => None,
        }
    }
}

/// An interface of the core protocol and of the data-control protocol.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Registry,
    Callback,
    Manager,
    Device,
    Offer,
    Source,
}

impl Kind {
    /// The highest version of this interface we speak.
    fn top(self) -> u32 {
        match self {
            Kind::Manager | Kind::Device => 2,
            _ => 1,
        }
    }

    /// The wire name of this interface.
    fn name(self) -> &'static str {
        match self {
            Kind::Registry => "wl_registry",
            Kind::Callback => "wl_callback",
            Kind::Manager => "zwlr_data_control_manager_v1",
            Kind::Device => "zwlr_data_control_device_v1",
            Kind::Offer => "zwlr_data_control_offer_v1",
            Kind::Source => "zwlr_data_control_source_v1",
        }
    }

    /// The interface a global's name names, among those we speak.
    fn of(name: &str) -> Option<Kind> {
        Some(match name {
            "zwlr_data_control_manager_v1" => Kind::Manager,
            _ => return None,
        })
    }
}

/// Encodes a request: `object` and `opcode` select it, the arguments follow, and file descriptors
/// go beside the bytes. Returns the message and how many descriptors it carries.
pub(super) fn encode(object: u32, opcode: u16, args: &[Arg]) -> (Vec<u8>, usize) {
    let mut body = Vec::new();
    let mut fds = 0;
    for arg in args {
        match arg {
            Arg::Uint(n) | Arg::Object(n) | Arg::New(n) => body.extend_from_slice(&n.to_ne_bytes()),
            Arg::Str(string) => {
                body.extend_from_slice(&(string.len() as u32 + 1).to_ne_bytes());
                body.extend_from_slice(string.as_bytes());
                body.push(0);
                body.resize(body.len().next_multiple_of(4), 0);
            }
            Arg::Fd => {
                body.extend_from_slice(&0u32.to_ne_bytes());
                fds += 1;
            }
        }
    }
    let size = 8 + body.len();
    let mut message = Vec::with_capacity(size);
    message.extend_from_slice(&object.to_ne_bytes());
    message.extend_from_slice(&(((size as u32) << 16) | u32::from(opcode)).to_ne_bytes());
    message.extend_from_slice(&body);
    (message, fds)
}

/// Decodes the first message of `opcode` for an object of `kind` at the start of `buf`: its
/// arguments and the size in bytes of the message, or `None` while the message is incomplete or
/// unlike its signature. `Arg::Fd` stands for the next descriptor sent beside the messages.
pub(super) fn decode(kind: Kind, opcode: u16, buf: &[u8]) -> Option<(Vec<Arg>, usize)> {
    if buf.len() < 8 {
        return None;
    }
    let size = (u32::from_ne_bytes(buf[4..8].try_into().ok()?) >> 16) as usize;
    if size < 8 || size > buf.len() {
        return None;
    }
    let (mut at, end) = (8, size);
    // The arguments of every event we act on, in the order the protocol lists them. Events of
    // other opcodes, like `leave` and `cancelled`, take none and are ignored.
    let args = match (kind, opcode) {
        (Kind::Registry, 0) => vec![
            Arg::Uint(read_word(buf, &mut at)?),
            read_string(buf, &mut at, end)?,
            Arg::Uint(read_word(buf, &mut at)?),
        ],
        (Kind::Callback, 0) => vec![Arg::Uint(read_word(buf, &mut at)?)],
        (Kind::Device, 0) => vec![Arg::New(read_word(buf, &mut at)?)], // data_offer
        (Kind::Device, 1) => vec![
            // enter: the serial of the input that led here, and the offer taken along.
            Arg::Uint(read_word(buf, &mut at)?),
            Arg::Object(read_word(buf, &mut at)?),
        ],
        (Kind::Device, 3) => vec![Arg::Object(read_word(buf, &mut at)?)], // selection
        (Kind::Offer, 0) | (Kind::Source, 2) => {
            // offer and offered: a mime type the source can give.
            vec![read_string(buf, &mut at, end)?]
        }
        (Kind::Source, 0) => {
            // send: the mime type asked for, and the descriptor to write it to.
            vec![read_string(buf, &mut at, end)?, Arg::Fd]
        }
        _ => Vec::new(),
    };
    if at > end {
        return None;
    }
    Some((args, size))
}

/// Reads a word at `at`, and steps past it.
fn read_word(buf: &[u8], at: &mut usize) -> Option<u32> {
    let word = u32::from_ne_bytes(buf.get(*at..*at + 4)?.try_into().ok()?);
    *at += 4;
    Some(word)
}

/// Reads a string argument at `at`, which starts at its length word, and steps past its padding.
fn read_string(buf: &[u8], at: &mut usize, end: usize) -> Option<Arg> {
    let len = read_word(buf, at)? as usize;
    if len == 0 || *at + len > end {
        return None;
    }
    let text = buf[*at..*at + len - 1].to_vec();
    *at += len.next_multiple_of(4);
    Some(Arg::Str(String::from_utf8_lossy(&text).into_owned()))
}

/// The mime an offer is worth asking for, preferring UTF-8 plain text: `None` if it has no text.
pub(super) fn text_mime<'a>(mimes: &'a [String]) -> Option<&'a String> {
    mimes
        .iter()
        .find(|mime| mime.as_str() == UTF8)
        .or_else(|| mimes.iter().find(|mime| mime.starts_with(PLAIN)))
}

/// What the socket gave: a message, nothing within the wait, or a connection that ended.
enum Incoming {
    Message(u32, u16, Vec<Arg>, usize),
    Idle,
    Dead,
}

/// A connection of our own to the compositor, speaking the protocol by hand. Object ids run on
/// from the ones the startup binds, and are never reused.
struct Session {
    /// The socket, written to under lock, and read from by one thread at a time.
    socket: Mutex<UnixStream>,
    /// Bytes of the messages read so far but not yet whole.
    back: Mutex<Vec<u8>>,
    /// Descriptors the compositor sent beside its messages, waiting to be taken.
    arrived: Mutex<Vec<RawFd>>,
    /// The interface of every object we know of, by id.
    kinds: Mutex<HashMap<u32, Kind>>,
    /// The mime types of every offer, by id.
    mimes: Mutex<HashMap<u32, Vec<String>>>,
    /// The text we serve while we own the selection.
    owned: Mutex<Option<String>>,
    /// The text of the clipboard's current selection, when it has any.
    other: Mutex<Option<String>>,
    /// The serial of the last input the seat reported, for `set_selection`.
    serial: Mutex<u32>,
    /// The id of the next object we create.
    next: Mutex<u32>,
    /// The manager that makes devices and sources.
    manager: u32,
    /// The device watching the clipboard.
    device: u32,
}

/// Connected on first use; a failure is not retried.
static SESSION: OnceLock<Option<&'static Session>> = OnceLock::new();

/// The clipboard's connection, opened once.
fn connect() -> Option<&'static Session> {
    *SESSION.get_or_init(|| {
        let session = Session::connect()?;
        std::thread::Builder::new()
            .name("guirs-clipboard-wl".into())
            .spawn(move || session.serve())
            .ok()?;
        Some(session)
    })
}

impl Session {
    /// Connects to the compositor, learns its globals, and binds the clipboard's device.
    fn connect() -> Option<&'static Session> {
        let mut session = Session {
            socket: Mutex::new(socket()?),
            back: Mutex::new(Vec::new()),
            arrived: Mutex::new(Vec::new()),
            kinds: Mutex::new(HashMap::new()),
            mimes: Mutex::new(HashMap::new()),
            owned: Mutex::new(None),
            other: Mutex::new(None),
            serial: Mutex::new(0),
            next: Mutex::new(4),
            manager: 0,
            device: 0,
        };
        session.kinds.insert(2, Kind::Registry);
        // The registry, and a callback to know when it has told us of every global.
        session.send(1, 1, &[Arg::New(2)], &mut [])?;
        let done = session.take();
        session.send(1, 0, &[Arg::New(done)], &mut [])?;
        let globals = session.roundtrip(done)?;
        // The manager, a seat, and the device that watches the clipboard of that seat.
        let (name, version) =
            globals.iter().find(|(_, interface, _)| Kind::of(interface).is_some())?.clone();
        let manager = session.take();
        session.kinds.insert(manager, Kind::Manager);
        session.send(
            2,
            0,
            &[
                Arg::Uint(name),
                Arg::Str(Kind::Manager.name().into()),
                Arg::Uint(Kind::Manager.top().min(version)),
                Arg::New(manager),
            ],
            &mut [],
        )?;
        let (seat, version) = globals
            .iter()
            .find(|(_, interface, _)| interface == "wl_seat")
            .map(|(name, _, version)| (*name, *version))?;
        let seat_id = session.take();
        session.send(
            2,
            0,
            &[
                Arg::Uint(seat),
                Arg::Str("wl_seat".into()),
                Arg::Uint(version.min(5)),
                Arg::New(seat_id),
            ],
            &mut [],
        )?;
        let device = session.take();
        session.send(
            manager,
            1,
            &[Arg::New(device), Arg::Object(seat_id)],
            &mut [],
        )?;
        session.kinds.insert(device, Kind::Device);
        session.device = device;
        session.manager = manager;
        // One more round, for the selection the clipboard already holds.
        let done = session.take();
        session.send(1, 0, &[Arg::New(done)], &mut [])?;
        session.roundtrip(done)?;
        Some(Box::leak(Box::new(session)))
    }

    /// The id for the next object we create.
    fn take(&self) -> u32 {
        let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        let id = *next;
        *next += 1;
        id
    }

    /// Encodes and sends a request from `object`, taking its descriptors from `fds`, and flushes.
    fn send(&self, object: u32, opcode: u16, args: &[Arg], fds: &mut Vec<RawFd>) -> Option<()> {
        let (message, count) = encode(object, opcode, args);
        let mut socket = self.socket.lock().unwrap_or_else(PoisonError::into_inner);
        if count == 0 {
            socket.write_all(&message).ok()?;
        } else if fds.len() >= count {
            write_fds(&socket, &message, &fds[..count])?;
            fds.drain(..count);
        } else {
            return None;
        }
        socket.flush().ok()
    }

    /// Reads events until the callback `done` reports, which the compositor sends once it has
    /// answered everything sent before the `sync` that created it. Answers the globals it told
    /// of along the way.
    fn roundtrip(&mut self, done: u32) -> Option<Vec<(u32, String, u32)>> {
        let mut globals = Vec::new();
        let deadline = Instant::now() + TIMEOUT;
        while Instant::now() < deadline {
            match self.read_event() {
                Incoming::Message(object, opcode, args, _) => {
                    if object == done && opcode == 0 && args.first().and_then(Arg::word).is_some() {
                        return Some(globals);
                    }
                    self.handle(object, opcode, args, &mut globals);
                }
                Incoming::Idle => {}
                Incoming::Dead => return None,
            }
        }
        None
    }

    /// Acts on one event, keeping what the clipboard needs: the globals, the offers and their
    /// mime types, the seat's serial, and the selection's text.
    fn handle(
        &self,
        object: u32,
        opcode: u16,
        args: Vec<Arg>,
        globals: &mut Vec<(u32, String, u32)>,
    ) {
        match (self.kind(object), opcode) {
            (Kind::Registry, 0) if args.len() == 3 => {
                // global: name, interface, version.
                if let (Some(name), Some(interface), Some(version)) =
                    (args[0].word(), args[1].text(), args[2].word())
                {
                    globals.push((name, interface.to_owned(), version));
                }
            }
            (Kind::Device, 0) => {
                // data_offer: a new offer, empty until its mime types arrive.
                if let Some(offer) = args.first().and_then(Arg::word) {
                    self.kinds
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .insert(offer, Kind::Offer);
                    self.mimes
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .insert(offer, Vec::new());
                }
            }
            (Kind::Device, 1) => {
                // enter: the serial of the input to set the selection with.
                if let Some(serial) = args.first().and_then(Arg::word) {
                    *self.serial.lock().unwrap_or_else(PoisonError::into_inner) = serial;
                }
            }
            (Kind::Device, 3) => {
                // selection: the offer holding the clipboard's contents now.
                self.take_selection(args.first().and_then(Arg::word).unwrap_or(0));
            }
            (Kind::Offer, 0) | (Kind::Source, 2) => {
                // offer and offered: a mime type the source can give.
                if let Some(mime) = args.first().and_then(Arg::text) {
                    self.mimes
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .entry(object)
                        .or_default()
                        .push(mime.to_owned());
                }
            }
            (Kind::Source, 0) => {
                // send: another program asks for what we own.
                let mime = args.first().and_then(Arg::text).unwrap_or("");
                let owned = self.owned.lock().unwrap_or_else(PoisonError::into_inner);
                if owned.is_some() && (mime == UTF8 || mime.starts_with(PLAIN)) {
                    drop(owned);
                    self.give_text();
                }
            }
            (Kind::Source, 1) => {
                // cancelled: the compositor took the selection from us.
                *self.owned.lock().unwrap_or_else(PoisonError::into_inner) = None;
            }
            _ => {}
        }
    }

    /// The interface of `object`, or the callback's for the objects we need not know.
    fn kind(&self, object: u32) -> Kind {
        self.kinds
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&object)
            .copied()
            .unwrap_or(Kind::Callback)
    }

    /// Stores the text of `offer`, the clipboard's selection, reading it through a socket pair of
    /// our own that the compositor writes into and closes.
    fn take_selection(&self, offer: u32) {
        if offer == 0 || self.owned.lock().unwrap_or_else(PoisonError::into_inner).is_some() {
            return;
        }
        let mime = {
            let mimes = self.mimes.lock().unwrap_or_else(PoisonError::into_inner);
            mimes.get(&offer).and_then(|mimes| text_mime(mimes).cloned())
        };
        let Some(mime) = mime else { return };
        let (mut mine, theirs) = match UnixStream::pair() {
            Ok(pair) => pair,
            Err(_) => return,
        };
        timed(&mine);
        let mut fds = vec![theirs.into_raw_fd()];
        if self.send(offer, 0, &[Arg::Str(mime), Arg::Fd], &mut fds).is_none() {
            if let Some(fd) = fds.pop() {
                // SAFETY: the descriptor we meant to hand the compositor, still ours
                drop(unsafe { UnixStream::from_raw_fd(fd) });
            }
            return;
        }
        let mut text = Vec::new();
        let mut chunk = [0u8; 8192];
        let deadline = Instant::now() + TIMEOUT;
        while text.len() < MAX_BYTES && Instant::now() < deadline {
            match mine.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(read) => text.extend_from_slice(&chunk[..read]),
            }
        }
        *self.other.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(String::from_utf8_lossy(&text).into_owned());
    }

    /// Serves the selection for as long as the connection lasts: it receives what others own, and
    /// hands out what we own when another program asks.
    fn serve(&self) {
        loop {
            match self.read_event() {
                Incoming::Message(object, opcode, args, _) => {
                    self.handle(object, opcode, args, &mut Vec::new())
                }
                Incoming::Idle => {}
                Incoming::Dead => return,
            }
        }
    }

    /// Writes our text to the descriptor another program asked through, which the compositor sent
    /// beside its `send` event.
    fn give_text(&self) {
        let fd = self.arrived.lock().unwrap_or_else(PoisonError::into_inner).pop();
        let Some(fd) = fd else { return };
        let mut stream = unsafe {
            // SAFETY: a descriptor the compositor sent us, and ours alone now
            UnixStream::from_raw_fd(fd)
        };
        let text = self.owned.lock().unwrap_or_else(PoisonError::into_inner).clone();
        if let Some(text) = text {
            let _ = stream.write_all(text.as_bytes());
            let _ = stream.flush();
        }
    }

    /// Reads the socket for the next message, waiting at most `TIMEOUT`.
    fn read_event(&self) -> Incoming {
        let mut back = self.back.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if back.len() >= 8 {
                let object = u32::from_ne_bytes(back[0..4].try_into().unwrap());
                let head = u32::from_ne_bytes(back[4..8].try_into().unwrap());
                let (opcode, size) = ((head & 0xFFFF) as u16, (head >> 16) as usize);
                if size < 8 {
                    // A header like this cannot happen on a healthy connection; drop what we
                    // hold rather than chase a message that is not there.
                    back.clear();
                    return Incoming::Idle;
                }
                if size <= back.len() {
                    let kind = self.kind(object);
                    return match decode(kind, opcode, &back) {
                        Some((args, _)) => {
                            back.drain(..size);
                            Incoming::Message(object, opcode, args, size)
                        }
                        None => {
                            back.drain(..size);
                            Incoming::Idle
                        }
                    };
                }
            }
            let mut chunk = [0u8; 4096];
            let (read, fds) = {
                let socket = self.socket.lock().unwrap_or_else(PoisonError::into_inner);
                read_fds(&socket, &mut chunk)
            };
            match read {
                Some(0) => {}
                Some(read) => {
                    back.extend_from_slice(&chunk[..read]);
                    self.arrived.lock().unwrap_or_else(PoisonError::into_inner).extend(fds);
                }
                None => return Incoming::Dead,
            }
        }
    }
}

/// The compositor's socket: the descriptor `WAYLAND_SOCKET` hands us, or the socket at
/// `WAYLAND_DISPLAY` within `XDG_RUNTIME_DIR`, or the default one.
fn socket() -> Option<UnixStream> {
    if let Ok(desc) = std::env::var("WAYLAND_SOCKET") {
        let fd: RawFd = desc.trim().parse().ok()?;
        return Some(unsafe {
            // SAFETY: `WAYLAND_SOCKET` hands us the ownership of this descriptor
            UnixStream::from_raw_fd(fd)
        });
    }
    let display = std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".into());
    let path = match std::path::Path::new(&display).is_absolute() {
        true => display,
        false => format!("{}/{display}", std::env::var("XDG_RUNTIME_DIR").ok()?),
    };
    let stream = UnixStream::connect(path).ok()?;
    timed(&stream);
    Some(stream)
}

/// Writes `message` with `fds` beside it on the socket, as control data of the `SCM_RIGHTS` kind:
/// the compositor receives copies of the descriptors.
fn write_fds(socket: &UnixStream, message: &[u8], fds: &[RawFd]) -> Option<()> {
    let body = libc::iovec {
        iov_base: message.as_ptr().cast_mut().cast(),
        iov_len: message.len(),
    };
    let room =
        libc::CMSG_SPACE((fds.len() * std::mem::size_of::<RawFd>()) as libc::c_uint) as usize;
    let mut control = vec![0u8; room];
    unsafe {
        // SAFETY: the buffer holds one control message header and the descriptors after it,
        // within the room `CMSG_SPACE` promised
        let header = control.as_mut_ptr().cast::<libc::cmsghdr>();
        (*header).cmsg_len =
            libc::CMSG_LEN((fds.len() * std::mem::size_of::<RawFd>()) as libc::c_uint) as usize;
        (*header).cmsg_level = libc::SOL_SOCKET;
        (*header).cmsg_type = libc::SCM_RIGHTS;
        libc::CMSG_DATA(header)
            .cast::<RawFd>()
            .copy_from_nonoverlapping(fds.as_ptr(), fds.len());
    }
    let mut body = body;
    let letter = libc::msghdr {
        msg_name: std::ptr::null_mut(),
        msg_namelen: 0,
        msg_iov: &mut body,
        msg_iovlen: 1,
        msg_control: control.as_mut_ptr().cast(),
        msg_controllen: room,
        msg_flags: 0,
    };
    let sent = libc::sendmsg(socket.as_raw_fd(), &letter, 0);
    (sent == message.len() as libc::ssize_t).then_some(())
}

/// Reads the socket for at most `TIMEOUT`, answering the bytes read and the descriptors that came
/// beside them: `None` once the connection ends, `Some(0)` while the compositor stays quiet.
fn read_fds(socket: &UnixStream, buffer: &mut [u8]) -> Option<(usize, Vec<RawFd>)> {
    let mut body = libc::iovec {
        iov_base: buffer.as_mut_ptr().cast(),
        iov_len: buffer.len(),
    };
    // Room for a few descriptors at once: they ride in their own control message.
    let room = libc::CMSG_SPACE(4 * std::mem::size_of::<RawFd>() as libc::c_uint) as usize;
    let mut control = vec![0u8; room];
    let mut letter = libc::msghdr {
        msg_name: std::ptr::null_mut(),
        msg_namelen: 0,
        msg_iov: &mut body,
        msg_iovlen: 1,
        msg_control: control.as_mut_ptr().cast(),
        msg_controllen: room,
        msg_flags: 0,
    };
    let read = libc::recvmsg(socket.as_raw_fd(), &mut letter, 0);
    if read < 0 {
        return match std::io::Error::last_os_error().raw_os_error() {
            Some(libc::EAGAIN) | Some(libc::EWOULDBLOCK) | Some(libc::EINTR) => {
                Some((0, Vec::new()))
            }
            _ => None,
        };
    }
    if read == 0 {
        return None;
    }
    let mut fds = Vec::new();
    unsafe {
        // SAFETY: the control messages, if any, lie wholly within the buffer we gave, and are
        // walked as `CMSG_FIRSTHDR` and `CMSG_NXTHDR` walk them
        let mut header = libc::CMSG_FIRSTHDR(&letter);
        while !header.is_null() {
            if (*header).cmsg_level == libc::SOL_SOCKET && (*header).cmsg_type == libc::SCM_RIGHTS {
                let data = libc::CMSG_DATA(header).cast::<RawFd>();
                let count = ((*header).cmsg_len - libc::CMSG_LEN(0) as usize)
                    / std::mem::size_of::<RawFd>();
                fds.extend(std::slice::from_raw_parts(data, count).iter().copied());
            }
            header = libc::CMSG_NXTHDR(&letter, header);
        }
    }
    Some((read as usize, fds))
}

/// Sets the receive timeout of a socket, for we must not wait on the compositor for long.
fn timed(stream: &UnixStream) {
    let wait = libc::timeval {
        tv_sec: TIMEOUT.as_secs() as libc::time_t,
        tv_usec: TIMEOUT.subsec_micros() as libc::suseconds_t,
    };
    unsafe {
        // SAFETY: a plain socket option on our own descriptor
        libc::setsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_RCVTIMEO,
            &wait as *const libc::timeval as *const libc::c_void,
            std::mem::size_of_val(&wait) as libc::socklen_t,
        );
    }
}

/// The clipboard's text: ours while we own it with text, else the selection's. `None` without a
/// compositor speaking the protocol, so the caller falls back to X11.
pub(super) fn text() -> Option<String> {
    let session = connect()?;
    if let Some(owned) = session.owned.lock().unwrap_or_else(PoisonError::into_inner).clone() {
        return Some(owned);
    }
    session.other.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Offers `text` as the clipboard's contents, through a source of our own. `false` when the
/// compositor does not speak the protocol, so the caller falls back to X11.
pub(super) fn set_text(text: &str) -> bool {
    let Some(session) = connect() else {
        return false;
    };
    let source = session.take();
    session.kinds.insert(source, Kind::Source);
    let mut fds = Vec::new();
    let offered = session.send(session.manager, 0, &[Arg::New(source)], &mut fds).is_some()
        && session.send(source, 0, &[Arg::Str(UTF8.into())], &mut fds).is_some()
        && session
            .send(
                session.device,
                0,
                &[
                    Arg::Object(source),
                    Arg::Uint(*session.serial.lock().unwrap_or_else(PoisonError::into_inner)),
                ],
                &mut fds,
            )
            .is_some();
    if !offered {
        return false;
    }
    *session.owned.lock().unwrap_or_else(PoisonError::into_inner) = Some(text.into());
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The registry request, with its new object's id.
    #[test]
    fn encodes_a_simple_request() {
        let (message, fds) = encode(1, 1, &[Arg::New(2)]);
        assert_eq!(fds, 0);
        assert_eq!(message.len(), 12);
        let mut expected = Vec::new();
        expected.extend_from_slice(&1u32.to_ne_bytes());
        expected.extend_from_slice(&((12u32 << 16) | 1).to_ne_bytes());
        expected.extend_from_slice(&2u32.to_ne_bytes());
        assert_eq!(message, expected);
    }

    /// Strings go NUL-terminated and padded to a word, with their length counting the NUL.
    #[test]
    fn encodes_strings_padded() {
        let (message, fds) = encode(
            2,
            0,
            &[
                Arg::Uint(7),
                Arg::Str("wl_seat".into()),
                Arg::Uint(5),
                Arg::New(4),
            ],
        );
        assert_eq!(fds, 0);
        // Header, name, "wl_seat\0" (8 bytes, already a word), version, new id.
        assert_eq!(message.len(), 8 + 4 + 8 + 4 + 4);
        assert_eq!(&message[12..20], b"wl_seat\0\0");
        assert_eq!(message.len() % 4, 0);
    }

    /// A global event decodes into its name, interface and version.
    #[test]
    fn decodes_a_global() {
        let (whole, _) = encode(
            2,
            0,
            &[Arg::Uint(5), Arg::Str("wl_seat".into()), Arg::Uint(5)],
        );
        let (args, read) = decode(Kind::Registry, 0, &whole).expect("a complete global");
        assert_eq!(read, whole.len());
        assert_eq!(
            args,
            vec![Arg::Uint(5), Arg::Str("wl_seat".into()), Arg::Uint(5)]
        );
    }

    /// An incomplete message is left for the next read, and a whole one is read once.
    #[test]
    fn reads_whole_messages_only() {
        let (whole, _) = encode(4, 3, &[Arg::Object(9)]);
        let (args, read) = decode(Kind::Device, 3, &whole).expect("a complete selection");
        assert_eq!(args, vec![Arg::Object(9)]);
        assert_eq!(read, 12);
        assert_eq!(decode(Kind::Device, 3, &whole[..7]), None);
        assert_eq!(decode(Kind::Device, 3, &whole[..11]), None);
    }

    /// The selection event tells whether the clipboard holds anything at all.
    #[test]
    fn decodes_an_empty_selection() {
        let (whole, _) = encode(4, 3, &[Arg::Object(0)]);
        let (args, _) = decode(Kind::Device, 3, &whole).expect("an empty selection");
        assert_eq!(args, vec![Arg::Object(0)]);
    }

    /// An enter event gives the serial of the input and the offer that came with it.
    #[test]
    fn decodes_an_enter() {
        let (whole, _) = encode(4, 1, &[Arg::Uint(1234), Arg::Object(7)]);
        let (args, _) = decode(Kind::Device, 1, &whole).expect("a complete enter");
        assert_eq!(args, vec![Arg::Uint(1234), Arg::Object(7)]);
    }

    /// A source asked to send names its mime and takes a descriptor beside the message.
    #[test]
    fn decodes_a_send() {
        let (whole, fds) = encode(9, 0, &[Arg::Str(UTF8.into()), Arg::Fd]);
        assert_eq!(fds, 1);
        let (args, _) = decode(Kind::Source, 0, &whole).expect("a complete send");
        assert_eq!(args, vec![Arg::Str(UTF8.into()), Arg::Fd]);
    }

    /// An offer names the mime types it can give, and we prefer UTF-8.
    #[test]
    fn prefers_utf8_text() {
        assert_eq!(text_mime(&[]), None);
        let mimes = |list: &[&str]| list.iter().map(|mime| mime.to_string()).collect::<Vec<_>>();
        assert_eq!(
            text_mime(&mimes(&["text/plain", UTF8])).map(String::as_str),
            Some(UTF8)
        );
        assert_eq!(
            text_mime(&mimes(&[
                "image/png",
                "text/plain;charset=iso-8859-1",
                "text/plain"
            ]))
            .map(String::as_str),
            Some("text/plain")
        );
        assert_eq!(text_mime(&mimes(&["image/png"])), None);
    }
}
