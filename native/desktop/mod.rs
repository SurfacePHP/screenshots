mod abi;

use serde_json::{json, Value};
use std::{
    sync::{
        mpsc::{self, Receiver, TryRecvError},
        Mutex,
    },
    time::Instant,
};
type Reply = Result<Value, String>;
struct Job {
    id: String,
    start: Instant,
    rx: Receiver<Reply>,
}
static JOB: Mutex<Option<Job>> = Mutex::new(None);
fn dispatch(op: &str, p: &Value) -> Reply {
    let mut slot = JOB.lock().map_err(|_| "worker unavailable")?;
    if op == "poll" {
        let job = slot
            .as_ref()
            .filter(|j| p["request"] == j.id)
            .ok_or("unknown request")?;
        let result = match job.rx.try_recv() {
            Ok(v) => v.map(|v| json!({"done":true,"value":v})),
            Err(TryRecvError::Empty) if job.start.elapsed().as_secs() < 600 => {
                return Ok(json!({"done":false}))
            }
            _ => Err("worker interrupted or timed out".into()),
        };
        *slot = None;
        return result;
    }
    if slot
        .as_ref()
        .is_some_and(|j| j.start.elapsed().as_secs() < 600)
    {
        return Err("busy".into());
    }
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        .to_string();
    let (tx, rx) = mpsc::channel();
    let op = op.to_owned();
    let p = p.clone();
    std::thread::Builder::new()
        .spawn(move || {
            let _ = tx.send(perform(&op, &p).map_err(|e| e.to_string()));
        })
        .map_err(|_| "cannot spawn worker")?;
    *slot = Some(Job {
        id: id.clone(),
        rx,
        start: Instant::now(),
    });
    Ok(json!({"request":id}))
}
type Outcome<T = Value> = Result<T, Box<dyn std::error::Error>>;
use std::path::PathBuf;
fn root() -> Outcome<PathBuf> {
    if let Some(dir) = std::env::var_os("SURFACE_DATA_DIR") {
        return Ok(dir.into());
    }
    let id = std::env::var("SURFACE_APP_ID")?;
    if id.is_empty()
        || id.starts_with('.')
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".-_".contains(&c))
    {
        return Err("invalid app ID".into());
    }
    let base = if cfg!(windows) {
        PathBuf::from(std::env::var("APPDATA")?)
    } else if cfg!(target_os = "macos") {
        PathBuf::from(std::env::var("HOME")?).join("Library/Application Support")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or(PathBuf::from(std::env::var("HOME")?).join(".local/share"))
    };
    Ok(base.join(id))
}

fn directory() -> Outcome<PathBuf> {
    let path = root()?.join(env!("CARGO_PKG_NAME"));
    if !path.is_absolute() {
        return Err("absolute app data directory required".into());
    }
    std::fs::create_dir_all(&path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(path)
}

fn perform(op: &str, _: &Value) -> Outcome {
    match op {
        "isProtected" => return Ok(json!(false)),
        "protect" => return Err("screenshot protection unsupported".into()),
        "capture" => {}
        _ => return Err("unknown operation".into()),
    }
    let output = tempfile::Builder::new()
        .suffix(".png")
        .tempfile_in(directory()?)?
        .into_temp_path();
    #[cfg(target_os = "linux")]
    {
        let uri = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(async {
                let shot = ashpd::desktop::screenshot::Screenshot::request()
                    .interactive(true)
                    .modal(true)
                    .send()
                    .await?
                    .response()?;
                Ok::<_, ashpd::Error>(shot.uri().clone())
            })?;
        let src = uri
            .to_file_path()
            .map_err(|_| "portal returned nonlocal file")?;
        std::fs::copy(src, &output)?;
    }
    #[cfg(target_os = "macos")]
    {
        if !std::process::Command::new("/usr/sbin/screencapture")
            .args(["-i", "-W", "-t", "png"])
            .arg(&output)
            .status()?
            .success()
        {
            return Err("capture cancelled".into());
        }
    }
    #[cfg(windows)]
    {
        let status=std::process::Command::new("powershell.exe").env("SURFACE_CAPTURE",&output).env("SURFACE_PID",std::process::id().to_string()).args(["-NoProfile","-NonInteractive","-Command",r#"
 $ErrorActionPreference='Stop'
 Add-Type -AssemblyName System.Drawing
 Add-Type 'using System; using System.Runtime.InteropServices; public class Screen { [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out System.Drawing.Rectangle r); [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr w,IntPtr d,uint f); }' -ReferencedAssemblies System.Drawing
 $w=(Get-Process -Id $env:SURFACE_PID).MainWindowHandle
 $r=New-Object Drawing.Rectangle
 if($w -eq 0 -or ![Screen]::GetWindowRect($w,[ref]$r)){exit 1}
 $b=New-Object Drawing.Bitmap ($r.Width-$r.X),($r.Height-$r.Y)
 $g=[Drawing.Graphics]::FromImage($b);$dc=$g.GetHdc()
 try {if(![Screen]::PrintWindow($w,$dc,2)){exit 2}} finally {$g.ReleaseHdc($dc);$g.Dispose()}
 $b.Save($env:SURFACE_CAPTURE,[Drawing.Imaging.ImageFormat]::Png);$b.Dispose()
 "#]).status()?;
        if !status.success() {
            return Err("window unavailable".into());
        }
    }
    use std::io::Read;
    let mut magic = [0u8; 8];
    std::fs::File::open(&output)?.read_exact(&mut magic)?;
    if magic != *b"\x89PNG\r\n\x1a\n" {
        return Err("invalid screenshot".into());
    }
    Ok(json!(output.keep()?))
}
