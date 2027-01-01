//! Finding Chromecasts through iOS's own Bonjour, which needs no leave for multicast.
#![allow(unsafe_code)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use crate::discovery::Device;

const SERVICE: &CStr = c"_googlecast._tcp";
const ADDED: u32 = 0x2;
const IPV4: u32 = 0x1;
const AF_INET: u8 = 2;
const POLLIN: i16 = 0x1;

type Ref = *mut c_void;

#[repr(C)]
struct Poll {
    fd: c_int,
    events: i16,
    revents: i16,
}

/// An IPv4 `sockaddr_in`, as far as it is read.
#[repr(C)]
struct Address {
    length: u8,
    family: u8,
    port: u16,
    address: [u8; 4],
}

type Browsed = unsafe extern "C" fn(
    Ref,
    u32,
    u32,
    i32,
    *const c_char,
    *const c_char,
    *const c_char,
    *mut c_void,
);
type Resolved = unsafe extern "C" fn(
    Ref,
    u32,
    u32,
    i32,
    *const c_char,
    *const c_char,
    u16,
    u16,
    *const u8,
    *mut c_void,
);
type Located =
    unsafe extern "C" fn(Ref, u32, u32, i32, *const c_char, *const Address, u32, *mut c_void);

unsafe extern "C" {
    fn DNSServiceBrowse(
        service: *mut Ref,
        flags: u32,
        interface: u32,
        kind: *const c_char,
        domain: *const c_char,
        answer: Browsed,
        context: *mut c_void,
    ) -> i32;
    fn DNSServiceResolve(
        service: *mut Ref,
        flags: u32,
        interface: u32,
        name: *const c_char,
        kind: *const c_char,
        domain: *const c_char,
        answer: Resolved,
        context: *mut c_void,
    ) -> i32;
    fn DNSServiceGetAddrInfo(
        service: *mut Ref,
        flags: u32,
        interface: u32,
        protocol: u32,
        host: *const c_char,
        answer: Located,
        context: *mut c_void,
    ) -> i32;
    fn DNSServiceRefSockFD(service: Ref) -> c_int;
    fn DNSServiceProcessResult(service: Ref) -> i32;
    fn DNSServiceRefDeallocate(service: Ref);
    fn poll(list: *mut Poll, count: u32, timeout: c_int) -> c_int;
}

/// A question to Bonjour, and its answers so far; it ends as this is dropped.
struct Question<T> {
    service: Ref,
    answers: Box<RefCell<Vec<T>>>,
}

impl<T> Question<T> {
    /// `start` gets where the question goes and the context its answers take.
    fn ask(start: impl FnOnce(*mut Ref, *mut c_void) -> i32) -> io::Result<Self> {
        let answers: Box<RefCell<Vec<T>>> = Box::default();
        let mut service = null_mut();
        match start(&mut service, (&raw const *answers).cast_mut().cast()) {
            0 => Ok(Self { service, answers }),
            error => Err(io::Error::other(format!("Bonjour's error {error}"))),
        }
    }
}

impl<T> Drop for Question<T> {
    fn drop(&mut self) {
        // SAFETY: Bonjour made it, and it is let go of once.
        unsafe { DNSServiceRefDeallocate(self.service) }
    }
}

struct Instance {
    name: CString,
    kind: CString,
    domain: CString,
    interface: u32,
}

struct Service {
    host: CString,
    interface: u32,
    port: u16,
    text: HashMap<String, String>,
}

unsafe extern "C" fn browsed(
    _: Ref,
    flags: u32,
    interface: u32,
    error: i32,
    name: *const c_char,
    kind: *const c_char,
    domain: *const c_char,
    context: *mut c_void,
) {
    if error != 0 || flags & ADDED == 0 {
        return;
    }
    // SAFETY: the context is the question's answers, and the texts are Bonjour's meanwhile.
    unsafe {
        let answers = &*context.cast::<RefCell<Vec<Instance>>>();
        answers.borrow_mut().push(Instance {
            name: CStr::from_ptr(name).into(),
            kind: CStr::from_ptr(kind).into(),
            domain: CStr::from_ptr(domain).into(),
            interface,
        });
    }
}

unsafe extern "C" fn resolved(
    _: Ref,
    _: u32,
    interface: u32,
    error: i32,
    _: *const c_char,
    host: *const c_char,
    port: u16,
    length: u16,
    text: *const u8,
    context: *mut c_void,
) {
    if error != 0 {
        return;
    }
    // SAFETY: as in `browsed`, and the text is as long as Bonjour says.
    unsafe {
        let text = if length == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(text, usize::from(length))
        };
        let answers = &*context.cast::<RefCell<Vec<Service>>>();
        answers.borrow_mut().push(Service {
            host: CStr::from_ptr(host).into(),
            interface,
            port: u16::from_be(port),
            text: fields(text),
        });
    }
}

unsafe extern "C" fn located(
    _: Ref,
    flags: u32,
    _: u32,
    error: i32,
    _: *const c_char,
    address: *const Address,
    _: u32,
    context: *mut c_void,
) {
    if error != 0 || flags & ADDED == 0 || address.is_null() {
        return;
    }
    // SAFETY: as in `browsed`, and the address is an IPv4 one where it says so.
    unsafe {
        if (*address).family == AF_INET {
            let answers = &*context.cast::<RefCell<Vec<Ipv4Addr>>>();
            answers.borrow_mut().push((*address).address.into());
        }
    }
}

/// Takes the questions' answers until `deadline`, or until each has one where `one` will do.
fn listen<T>(questions: &[Question<T>], deadline: Instant, one: bool) {
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let waiting: Vec<_> = questions
            .iter()
            .filter(|question| !one || question.answers.borrow().is_empty())
            .collect();
        if waiting.is_empty() {
            return;
        }
        // SAFETY: each question is Bonjour's until it is dropped, the list is as long as said,
        // and the answers come while nothing borrows them.
        unsafe {
            let mut list: Vec<Poll> = waiting
                .iter()
                .map(|question| Poll {
                    fd: DNSServiceRefSockFD(question.service),
                    events: POLLIN,
                    revents: 0,
                })
                .collect();
            let wait = left.as_millis().clamp(1, 1000) as c_int;
            if poll(list.as_mut_ptr(), list.len() as u32, wait) <= 0 {
                continue;
            }
            for (question, heard) in waiting.iter().zip(&list) {
                if heard.revents != 0 && DNSServiceProcessResult(question.service) != 0 {
                    return;
                }
            }
        }
    }
}

/// Asks for Chromecasts for `wait`.
pub(crate) fn discover(wait: Duration) -> io::Result<Vec<Device>> {
    let start = Instant::now();
    let deadline = start + wait;
    // SAFETY: in this and the questions below, the texts end in zero, and the context outlives
    // the question.
    let browse = Question::<Instance>::ask(|service, context| unsafe {
        DNSServiceBrowse(service, 0, 0, SERVICE.as_ptr(), null(), browsed, context)
    })?;
    listen(
        std::slice::from_ref(&browse),
        start + wait.mul_f32(0.6),
        false,
    );
    let instances = browse.answers.take();
    drop(browse);

    let (instances, resolves): (Vec<_>, Vec<_>) = instances
        .into_iter()
        .filter_map(|instance| {
            let question = Question::<Service>::ask(|service, context| unsafe {
                DNSServiceResolve(
                    service,
                    0,
                    instance.interface,
                    instance.name.as_ptr(),
                    instance.kind.as_ptr(),
                    instance.domain.as_ptr(),
                    resolved,
                    context,
                )
            });
            Some((instance, question.ok()?))
        })
        .unzip();
    listen(&resolves, start + wait.mul_f32(0.8), true);

    let (services, hosts): (Vec<_>, Vec<_>) = instances
        .into_iter()
        .zip(resolves)
        .filter_map(|(instance, resolve)| {
            let found = resolve.answers.take().pop()?;
            let question = Question::<Ipv4Addr>::ask(|service, context| unsafe {
                DNSServiceGetAddrInfo(
                    service,
                    0,
                    found.interface,
                    IPV4,
                    found.host.as_ptr(),
                    located,
                    context,
                )
            });
            Some(((instance, found), question.ok()?))
        })
        .unzip();
    listen(&hosts, deadline, true);

    let mut devices: Vec<Device> = services
        .into_iter()
        .zip(hosts)
        .filter_map(|((instance, mut service), host)| {
            let address = host.answers.take().pop()?;
            let name = instance.name.to_string_lossy().into_owned();
            Some(Device {
                id: service.text.remove("id").unwrap_or_else(|| name.clone()),
                name: service.text.remove("fn").unwrap_or(name),
                address: SocketAddr::new(address.into(), service.port),
            })
        })
        .collect();
    devices.sort_by_key(|device| device.name.to_lowercase());
    // One seen on two networks is there twice.
    let mut ids = std::collections::HashSet::new();
    devices.retain(|device| ids.insert(device.id.clone()));
    Ok(devices)
}

/// A TXT record's fields.
fn fields(mut data: &[u8]) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    while let Some((length, rest)) = data.split_first() {
        let (field, rest) = rest.split_at(rest.len().min(usize::from(*length)));
        if let Some((key, value)) = String::from_utf8_lossy(field).split_once('=') {
            fields.insert(key.to_owned(), value.to_owned());
        }
        data = rest;
    }
    fields
}
