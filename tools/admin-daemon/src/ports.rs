//! Port / process-tree helpers: netstat parsing, leftover cleanup, tree kill.
use std::{process::Stdio, time::Duration};

pub fn kill_tree(pid: u32) {
    #[cfg(windows)]
    let _ = std::process::Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    #[cfg(not(windows))]
    let _ = std::process::Command::new("kill")
        .arg(pid.to_string())
        .status();
}

/// PIDs listening on `port`, from `netstat -ano` output.
pub fn listening_pids(netstat: &str, port: u16) -> Vec<u32> {
    let suffix = format!(":{port}");
    let mut pids: Vec<u32> = netstat
        .lines()
        .filter_map(|l| {
            let cols: Vec<&str> = l.split_whitespace().collect();
            (cols.len() >= 5
                && (cols[0] == "TCP" || cols[0] == "TCPv6")
                && cols[1].ends_with(&suffix)
                && cols[3] == "LISTENING")
                .then(|| cols[4].parse().ok())
                .flatten()
        })
        .collect();
    pids.sort_unstable();
    pids.dedup();
    pids
}

/// Our own stack's programs. Anything else on our ports is left alone and reported.
fn is_ours(image: &str) -> bool {
    matches!(
        image.to_ascii_lowercase().as_str(),
        // cargo run -p server keeps cargo.exe as the child we track until the binary exits.
        "node.exe" | "server.exe" | "cargo.exe" | "node" | "server" | "cargo"
    )
}

/// Kills leftover game server / Vite processes holding `ports`. Returns what it freed,
/// or an error naming a foreign program it will not touch.
pub fn free_ports(ports: &[u16]) -> Result<Vec<String>, String> {
    if !cfg!(windows) {
        return Ok(Vec::new());
    }
    let mut netstat = String::new();
    for proto in ["TCP", "TCPv6"] {
        let out = std::process::Command::new("netstat")
            .args(["-ano", "-p", proto])
            .output()
            .map_err(|e| e.to_string())?;
        netstat.push_str(&String::from_utf8_lossy(&out.stdout));
        netstat.push('\n');
    }
    let mut freed = Vec::new();
    for &port in ports {
        for pid in listening_pids(&netstat, port) {
            let list = std::process::Command::new("tasklist")
                .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
                .output()
                .map_err(|e| e.to_string())?;
            let line = String::from_utf8_lossy(&list.stdout);
            let image = line
                .split(',')
                .next()
                .unwrap_or("")
                .trim_matches(|c| c == '"' || c == '\r' || c == '\n')
                .to_owned();
            if !is_ours(&image) {
                return Err(format!(
                    "port {port} is used by another program ({image}, PID {pid}); close it and start again"
                ));
            }
            kill_tree(pid);
            freed.push(format!(
                "stopped leftover {image} (PID {pid}) on port {port}"
            ));
        }
    }
    if !freed.is_empty() {
        std::thread::sleep(Duration::from_millis(500));
    }
    Ok(freed)
}

#[cfg(test)]
mod tests {
    use super::{is_ours, listening_pids};

    #[test]
    fn parses_netstat_listeners() {
        let n = "  Proto  Local Address          Foreign Address        State           PID\n\
                 \x20 TCP    127.0.0.1:8787         0.0.0.0:0              LISTENING       24724\n\
                 \x20 TCP    [::1]:5173             [::]:0                 LISTENING       21172\n\
                 \x20 TCP    127.0.0.1:51730        127.0.0.1:8787         ESTABLISHED     999\n\
                 \x20 TCP    0.0.0.0:15173          0.0.0.0:0              LISTENING       5\n";
        assert_eq!(listening_pids(n, 8787), vec![24724]);
        assert_eq!(listening_pids(n, 5173), vec![21172]);
        assert!(listening_pids(n, 9999).is_empty());
    }

    #[test]
    fn parses_ipv6_listeners() {
        let n = "  TCPv6  [::1]:5173             [::]:0                 LISTENING       111\n\
                 \x20 TCPv6  [::]:8787              [::]:0                 LISTENING       222\n\
                 \x20 TCPv6  [::1]:51730            [::1]:5173             ESTABLISHED     333\n\
                 \x20 TCPv6  [::]:15173             [::]:0                 LISTENING       444\n";
        assert_eq!(listening_pids(n, 5173), vec![111]);
        assert_eq!(listening_pids(n, 8787), vec![222]);
        assert!(listening_pids(n, 9999).is_empty());
    }

    #[test]
    fn only_our_programs_are_killed() {
        assert!(is_ours("node.exe"));
        assert!(is_ours("server.exe"));
        assert!(is_ours("cargo.exe"));
        assert!(!is_ours("chrome.exe"));
    }
}
