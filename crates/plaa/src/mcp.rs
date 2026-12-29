//! `plaa --mcp`: an MCP server on stdin and stdout for agents and other
//! programs. It holds no tools of its own: it relays the agent's calls
//! to the running plaa over the control channel, starting plaa first if
//! it is not running.

use std::io;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    InitializeRequestParams, InitializeResult, ListToolsResult, PaginatedRequestParams,
    ProgressNotificationParam, ServerCapabilities, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedSender;

use crate::control::{self, Client};

/// What agents read first about plaa's tools.
const INSTRUCTIONS: &str = "Controls plaa, the media player and editor, on the user's desktop, \
where the user may be watching or listening. list_windows gives the windows; other tools take a \
window number, or act on the window in front. Times are in seconds of what plays: the edited \
movie, once the file is edited. get_frames, get_levels, get_subtitles and get_sound read any part \
of it; the editing tools change it as the user would, each change undoable, apply_filter puts its \
picture or sound through FFmpeg filters, mix_in mixes another file's sound in with it, and export writes the result to a new file. Calls that \
take a while report their progress. The user's settings may make plaa ask them before an agent \
acts.";

/// How long to wait for a plaa this command started to open the control
/// channel.
const START_TIME: Duration = Duration::from_secs(20);

/// Serves MCP until the agent closes stdin.
pub fn run() -> io::Result<()> {
    let client = connect()?;
    let relay = Relay {
        client: Arc::new(Mutex::new(client)),
        agent: Arc::new(Mutex::new(Value::Null)),
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async move {
            let service = relay
                .serve(rmcp::transport::stdio())
                .await
                .map_err(io::Error::other)?;
            service.waiting().await.map_err(io::Error::other)?;
            Ok(())
        })
}

/// Connects to the running plaa, starting one if none answers.
fn connect() -> io::Result<Client> {
    let address = control::address()?;
    if let Ok(client) = Client::connect(&address) {
        return Ok(client);
    }
    start_plaa()?;
    let started = Instant::now();
    loop {
        match Client::connect(&address) {
            Ok(client) => return Ok(client),
            Err(error) if started.elapsed() > START_TIME => return Err(error),
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

/// Starts plaa on its own, away from this command's stdin and stdout and
/// its process group, so it outlives the agent.
fn start_plaa() -> io::Result<()> {
    // macOS ends an app in its sandbox that another one in it starts, so
    // there Launch Services starts plaa.
    let mut command = if plaa_store::paths::APP_STORE {
        let mut open = std::process::Command::new("/usr/bin/open");
        open.args(["-b", crate::app::APP_ID]);
        open
    } else {
        std::process::Command::new(std::env::current_exe()?)
    };
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x8;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
        keep_std_handles();
    }
    command.spawn().map(drop)
}

/// Stops plaa from inheriting this command's stdin and stdout pipes:
/// Windows hands a new process every inheritable handle, and an agent
/// waits for the pipes to close, which a running plaa would hold open.
#[cfg(windows)]
#[allow(unsafe_code)]
fn keep_std_handles() {
    use windows_sys::Win32::Foundation::{
        HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE, SetHandleInformation,
    };
    use windows_sys::Win32::System::Console::{
        GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
    };
    for which in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        // SAFETY: takes no pointers; a handle that is missing or not
        // inheritable is left as it is.
        unsafe {
            let handle = GetStdHandle(which);
            if !handle.is_null() && handle != INVALID_HANDLE_VALUE {
                SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0);
            }
        }
    }
}

#[derive(Clone)]
struct Relay {
    client: Arc<Mutex<Client>>,
    /// The agent's name, title and version, which plaa asks the user
    /// about.
    agent: Arc<Mutex<Value>>,
}

impl Relay {
    /// Calls plaa off the async thread, since the control client blocks.
    /// The outer error is a lost connection, the inner one plaa's answer.
    async fn call(
        &self,
        method: &'static str,
        params: Value,
    ) -> Result<Result<Value, control::Error>, ErrorData> {
        self.call_noting(method, params, None).await
    }

    /// Calls as [`Relay::call`] does, passing what plaa says while the
    /// call waits, such as for the user's answer, to `notes`.
    async fn call_noting(
        &self,
        method: &'static str,
        params: Value,
        notes: Option<UnboundedSender<(String, Option<f64>)>>,
    ) -> Result<Result<Value, control::Error>, ErrorData> {
        let client = self.client.clone();
        let answer = tokio::task::spawn_blocking(move || {
            client
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .call_noting(method, params, &mut |_, note| {
                    if let (Some(notes), Some(message)) = (&notes, note["message"].as_str()) {
                        let _ = notes.send((message.to_owned(), note["share"].as_f64()));
                    }
                })
        })
        .await
        .map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
        answer.map_err(|error| {
            ErrorData::internal_error(format!("lost the connection to plaa: {error}"), None)
        })
    }

    /// Calls plaa, where an answer that is an error fails the request.
    async fn call_or_fail(&self, method: &'static str, params: Value) -> Result<Value, ErrorData> {
        self.call(method, params)
            .await?
            .map_err(|error| ErrorData::internal_error(error.message, None))
    }
}

impl ServerHandler for Relay {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("plaa", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }

    async fn initialize(
        &self,
        request: InitializeRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<InitializeResult, ErrorData> {
        context.peer.set_peer_info(request.clone());
        // plaa asks the user before the first call of an agent it has not
        // seen, so it needs the agent's name.
        let agent = json!({
            "name": request.client_info.name,
            "title": request.client_info.title,
            "version": request.client_info.version,
        });
        *self
            .agent
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = agent.clone();
        // With outside control off, the agent still connects, and hears
        // why at its first call.
        self.call("agent/hello", agent).await?.ok();
        self.negotiate_initialize(&request)
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let tools = self.call_or_fail("tools/list", json!({})).await?;
        serde_json::from_value(tools)
            .map_err(|error| ErrorData::internal_error(error.to_string(), None))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        // What plaa says while the call waits, such as that the user must
        // allow it, goes to the agent as progress, if it asked for that.
        let (notes, mut noted) = tokio::sync::mpsc::unbounded_channel::<(String, Option<f64>)>();
        let peer = context.peer.clone();
        let token = context.meta.get_progress_token();
        let forward = tokio::spawn(async move {
            // Progress only grows: a note of a share done counts in
            // hundredths of the whole, others one more each.
            let mut progress: f64 = 0.0;
            while let Some((message, share)) = noted.recv().await {
                let Some(token) = &token else {
                    continue;
                };
                let note = match share {
                    Some(share) => {
                        progress = progress.max((share * 100.0).min(100.0));
                        ProgressNotificationParam::new(token.clone(), progress).with_total(100.0)
                    }
                    None => {
                        progress += 1.0;
                        ProgressNotificationParam::new(token.clone(), progress)
                    }
                };
                let _ = peer.notify_progress(note.with_message(message)).await;
            }
        });
        let agent = self
            .agent
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        let answer = self
            .call_noting(
                "tools/call",
                json!({ "agent": agent, "name": request.name, "arguments": request.arguments }),
                Some(notes),
            )
            .await;
        // The notes end with the call; send the last of them before the
        // answer.
        let _ = forward.await;
        let answer = answer?;
        // plaa's refusals go to the agent as the tool's failure, which it
        // reads, rather than as a broken request.
        let result = match answer {
            Ok(result) => serde_json::from_value::<CallToolResult>(result)
                .map_err(|error| ErrorData::internal_error(error.to_string(), None))?,
            Err(error) => CallToolResult::error(vec![ContentBlock::text(error.message)]),
        };
        Ok(result.into())
    }
}
