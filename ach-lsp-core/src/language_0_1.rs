//! Editor-facing metadata for Achronyme 0.1.0 host operations.

/// Tooling metadata for one host builtin introduced or formalized in 0.1.0.
pub struct HostBuiltin {
    pub name: &'static str,
    pub insert_text: &'static str,
    pub detail: &'static str,
    pub hover: &'static str,
    pub task_effect: bool,
}

pub const HOST_BUILTINS: &[HostBuiltin] = &[
    HostBuiltin {
        name: "cancel_check",
        insert_text: "cancel_check()",
        detail: "cancel_check() - observe cooperative cancellation without suspending",
        hover: "```ach\ncancel_check()\n```\nObserve a pending cancellation request. This task-effect call is immediate and is not written with `await`.",
        task_effect: true,
    },
    HostBuiltin {
        name: "channel",
        insert_text: "channel(${1:capacity})",
        detail: "channel(capacity) -> Channel - create a bounded channel",
        hover: "```ach\nlet messages = channel(capacity)\n```\nCreate an owned bounded channel. Capacity zero selects rendezvous mode.",
        task_effect: false,
    },
    HostBuiltin {
        name: "yield_now",
        insert_text: "yield_now()",
        detail: "await yield_now() - yield to the cooperative scheduler",
        hover: "```ach\nawait yield_now()\n```\nSuspend until this task reaches its next FIFO scheduler turn.",
        task_effect: true,
    },
    HostBuiltin {
        name: "sleep",
        insert_text: "sleep(${1:milliseconds})",
        detail: "await sleep(milliseconds) - bounded timer requiring clock authority",
        hover: "```ach\nawait sleep(milliseconds)\n```\nSuspend for a bounded duration. The program requests the `clock` capability.",
        task_effect: true,
    },
    HostBuiltin {
        name: "timeout_after",
        insert_text: "timeout_after(${1:milliseconds})",
        detail: "await timeout_after(milliseconds) - timer for timeout and race composition",
        hover: "```ach\nawait timeout_after(milliseconds)\n```\nCreate a bounded timer suspension for timeout and race composition. Requires `clock`.",
        task_effect: true,
    },
    HostBuiltin {
        name: "channel_send",
        insert_text: "channel_send(${1:channel}, ${2:value})",
        detail: "await channel_send(channel, value) - send with bounded backpressure",
        hover: "```ach\nawait channel_send(channel, value)\n```\nSend an immutable value. A full channel suspends the task and applies backpressure.",
        task_effect: true,
    },
    HostBuiltin {
        name: "channel_receive",
        insert_text: "channel_receive(${1:channel})",
        detail: "await channel_receive(channel) - receive the next channel value",
        hover: "```ach\nlet value = await channel_receive(channel)\n```\nReceive the next value, suspending while the bounded channel is empty.",
        task_effect: true,
    },
    HostBuiltin {
        name: "channel_close",
        insert_text: "channel_close(${1:channel})",
        detail: "channel_close(channel) - consume and close a channel",
        hover: "```ach\nchannel_close(channel)\n```\nConsume the owned channel and wake blocked operations with a closed-resource error.",
        task_effect: false,
    },
    HostBuiltin {
        name: "permit_pool",
        insert_text: "permit_pool(${1:limit})",
        detail: "permit_pool(limit) -> PermitPool - bound active work",
        hover: "```ach\nlet permits = permit_pool(limit)\n```\nCreate an owned permit controller for limiting active child work.",
        task_effect: false,
    },
    HostBuiltin {
        name: "bounded_server",
        insert_text: "bounded_server(${1:max_active})",
        detail: "bounded_server(max_active) -> PermitPool - bound active handlers",
        hover: "```ach\nlet handlers = bounded_server(max_active)\n```\nCreate the canonical permit controller for a server's active handlers.",
        task_effect: false,
    },
    HostBuiltin {
        name: "permit_acquire",
        insert_text: "permit_acquire(${1:pool})",
        detail: "await permit_acquire(pool) - wait for one bounded permit",
        hover: "```ach\nawait permit_acquire(pool)\n```\nConsume one permit, suspending while the configured active-work limit is reached.",
        task_effect: true,
    },
    HostBuiltin {
        name: "permit_release",
        insert_text: "permit_release(${1:pool})",
        detail: "await permit_release(pool) - return one bounded permit",
        hover: "```ach\nawait permit_release(pool)\n```\nReturn one permit after structured child cleanup has completed.",
        task_effect: true,
    },
    HostBuiltin {
        name: "read_line",
        insert_text: "read_line()",
        detail: "read_line() -> String - blocking console compatibility call",
        hover: "```ach\nlet line = read_line()\n```\nRead one console line. This compatibility call is bounded and blocking, so it is not awaited.",
        task_effect: false,
    },
    HostBuiltin {
        name: "read_file",
        insert_text: "read_file(${1:path})",
        detail: "read_file(path) -> String - blocking file compatibility call",
        hover: "```ach\nlet text = read_file(path)\n```\nRead a bounded whole file under an exact `file.read` root. This compatibility call is not awaited.",
        task_effect: false,
    },
    HostBuiltin {
        name: "write_file",
        insert_text: "write_file(${1:path}, ${2:text})",
        detail: "write_file(path, text) - blocking file compatibility call",
        hover: "```ach\nwrite_file(path, text)\n```\nWrite a bounded whole file under an exact `file.write` root. This compatibility call is not awaited.",
        task_effect: false,
    },
    HostBuiltin {
        name: "open_file",
        insert_text: "open_file(${1:path})",
        detail: "await open_file(path) -> File - open an owned file for reading",
        hover: "```ach\nlet file = await open_file(path)\n```\nOpen an owned file under an exact `file.read` root. The handle is closed by consumption or lexical cleanup.",
        task_effect: true,
    },
    HostBuiltin {
        name: "create_file",
        insert_text: "create_file(${1:path})",
        detail: "await create_file(path) -> File - create an owned file for writing",
        hover: "```ach\nlet file = await create_file(path)\n```\nCreate or truncate an owned file under an exact `file.write` root.",
        task_effect: true,
    },
    HostBuiltin {
        name: "file_read",
        insert_text: "file_read(${1:file}, ${2:max_bytes})",
        detail: "await file_read(file, max_bytes) -> Bytes - bounded owned-file read",
        hover: "```ach\nlet bytes = await file_read(file, max_bytes)\n```\nRead one bounded chunk while borrowing an owned file handle.",
        task_effect: true,
    },
    HostBuiltin {
        name: "file_write",
        insert_text: "file_write(${1:file}, ${2:value})",
        detail: "await file_write(file, value) -> Int - bounded owned-file write",
        hover: "```ach\nlet count = await file_write(file, value)\n```\nWrite one bounded String or Bytes chunk while borrowing an owned file handle.",
        task_effect: true,
    },
    HostBuiltin {
        name: "file_close",
        insert_text: "file_close(${1:file})",
        detail: "await file_close(file) - consume and close an owned file",
        hover: "```ach\nawait file_close(file)\n```\nConsume and close an owned file exactly once.",
        task_effect: true,
    },
    HostBuiltin {
        name: "tcp_connect",
        insert_text: "tcp_connect(${1:address})",
        detail: "await tcp_connect(address) -> Connection - connect to an exact granted address",
        hover: "```ach\nlet connection = await tcp_connect(address)\n```\nOpen an owned TCP connection to an exact numeric address granted by `network.connect`.",
        task_effect: true,
    },
    HostBuiltin {
        name: "tcp_listen",
        insert_text: "tcp_listen(${1:address})",
        detail: "await tcp_listen(address) -> Listener - listen on an exact granted address",
        hover: "```ach\nlet listener = await tcp_listen(address)\n```\nOpen an owned TCP listener on an exact numeric address granted by `network.listen`.",
        task_effect: true,
    },
    HostBuiltin {
        name: "tcp_accept",
        insert_text: "tcp_accept(${1:listener})",
        detail: "await tcp_accept(listener) -> Connection - accept one connection",
        hover: "```ach\nlet connection = await tcp_accept(listener)\n```\nSuspend until one connection is ready, borrowing the listener and returning an owned connection.",
        task_effect: true,
    },
    HostBuiltin {
        name: "tcp_read",
        insert_text: "tcp_read(${1:connection}, ${2:max_bytes})",
        detail: "await tcp_read(connection, max_bytes) -> Bytes | nil - bounded TCP read",
        hover: "```ach\nlet bytes = await tcp_read(connection, max_bytes)\n```\nRead one bounded chunk from an owned connection. `nil` reports EOF.",
        task_effect: true,
    },
    HostBuiltin {
        name: "tcp_write",
        insert_text: "tcp_write(${1:connection}, ${2:value})",
        detail: "await tcp_write(connection, value) -> Int - bounded TCP write",
        hover: "```ach\nlet count = await tcp_write(connection, value)\n```\nWrite a complete bounded String or Bytes chunk through the reactor.",
        task_effect: true,
    },
    HostBuiltin {
        name: "tcp_close",
        insert_text: "tcp_close(${1:connection})",
        detail: "await tcp_close(connection) - consume and close a TCP connection",
        hover: "```ach\nawait tcp_close(connection)\n```\nConsume and close an owned TCP connection exactly once.",
        task_effect: true,
    },
    HostBuiltin {
        name: "tcp_listener_close",
        insert_text: "tcp_listener_close(${1:listener})",
        detail: "await tcp_listener_close(listener) - consume and close a TCP listener",
        hover: "```ach\nawait tcp_listener_close(listener)\n```\nConsume and close an owned TCP listener exactly once.",
        task_effect: true,
    },
];

pub fn host_builtin(name: &str) -> Option<&'static HostBuiltin> {
    HOST_BUILTINS.iter().find(|builtin| builtin.name == name)
}

pub fn keyword_hover(word: &str) -> Option<&'static str> {
    match word {
        "concurrent" => Some(
            "```ach\nlet result = concurrent { ... }\n```\nCreate a lexical task scope. Normal exit joins every child; failure cancels siblings and waits for cleanup.",
        ),
        "spawn" => Some(
            "```ach\nlet task = spawn work(value)\n```\nStart a child task owned by the nearest `concurrent` scope. Task handles cannot escape their scope.",
        ),
        "await" => Some(
            "```ach\nlet value = await task\n```\nMark an explicit suspension point. Task-effect calls must be awaited unless they are the direct operand of `spawn`.",
        ),
        "outcome" => Some(
            "```ach\nlet result = await task as outcome\n```\nConvert task success or failure into a map with `ok`, `value`, or `error` fields.",
        ),
        "race" => Some(
            "```ach\nlet first = await [left, right] as race\n```\nReturn the first terminal task outcome, then cancel and join every losing task.",
        ),
        _ => None,
    }
}
