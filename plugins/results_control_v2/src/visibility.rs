//! Private 13.0.4 trial. Sample the stage after Smash updates the results
//! presentation. Only the results update may consume an input request.
use super::*;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::Mutex;

pub(super) const STATE_GLOBAL: usize = 0x52c2760;
const STATE_RESULT: u64 = 0x0bebc1a983;
const UPDATE: usize = 0x150e5f0;
const PRESENTATION: usize = 0x52c25d0;
const STAGE_SLOT: usize = 0x53299d8;
const MAX_GAP_MS: u64 = 250;
const CANCEL_MS: u64 = 5000;
static ORIGINAL: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static LAST_UPDATE: AtomicU64 = AtomicU64::new(0);
static EARLY: AtomicBool = AtomicBool::new(false);
static EVENTS: OnceLock<SyncSender<Event>> = OnceLock::new();
static VISIT: Mutex<Option<Visit>> = Mutex::new(None);

unsafe fn table_ok(base: usize) -> bool {
    let table = (base + (TABLE_GHIDRA - GHIDRA_BASE)) as *const usize;
    table.add(EXIT_INDEX).read() == base + (EXIT_GHIDRA - GHIDRA_BASE)
        && table.add(RESTART_INDEX).read() == base + (RESTART_GHIDRA - GHIDRA_BASE)
}

pub(super) unsafe fn verified(base: usize) -> bool {
    // Scene enqueue and both actions, results caller and update, presentation
    // fields, StageManager access, paired hide/restore operations and stop bit.
    const CHECKS: &[(usize, &[u32])] = &[
        (0x3726120, &[0xd10383ff, 0xf9005bf5, 0xa90c4ff4, 0xa90d7bfd]),
        (
            0x14d70e0,
            &[0xa9be4ff4, 0xa9017bfd, 0x910043fd, 0xa9502408, 0xeb08012a],
        ),
        (
            0x14d7770,
            &[0xa9be4ff4, 0xa9017bfd, 0x910043fd, 0xa9502408, 0xaa0003f3],
        ),
        (
            0x14d3aac,
            &[0xf001ef68, 0xf943b108, 0xf9400100, 0xaa0103f3, 0x9400eacd],
        ),
        (
            0x150e5f0,
            &[
                0xa9bd57f6, 0xa9014ff4, 0xa9027bfd, 0x910083fd, 0x9001eda8, 0xf942e915, 0xf94006b4,
            ],
        ),
        (0x150e64c, &[0xb942f108, 0xb9434289]),
        (0x150e70c, &[0xb9434688, 0x11000508, 0xb9034688]),
        (0x150e760, &[0x394d4108, 0x340001c8]),
        (0x22a7e4c, &[0xd0018409, 0xf944ed29, 0xf9400135]),
        (0x22a7ed8, &[0xb9416aa8, 0x11000509, 0xb9016aa9]),
        (0x22a7ef4, &[0xf940a6a0, 0xf900b2a0, 0xb4ffff60]),
        (0x22a7f00, &[0x394f1408, 0x35ffff28, 0x320003e8, 0x390f1408]),
        (0x260cd64, &[0xb9416a68, 0x71000508, 0x540001eb, 0xb9016a68]),
        (0x260cd8c, &[0x394f1408, 0x340000a8, 0xf9400008, 0x390f141f]),
        (0x26085d4, &[0x3905e274]),
    ];
    let len = (getRegionAddress(Region::Rodata) as usize).saturating_sub(base);
    for &(off, words) in CHECKS {
        if off + words.len() * 4 > len
            || std::slice::from_raw_parts((base + off) as *const u32, words.len()) != words
        {
            log(&format!(
                "13.0.4 instruction mismatch at {:#x}",
                GHIDRA_BASE + off
            ));
            return false;
        }
    }
    table_ok(base)
}

pub(super) fn install(base: usize) -> Option<Receiver<Event>> {
    let (tx, rx) = sync_channel(128);
    EVENTS.set(tx).ok()?;
    unsafe {
        A64HookFunction(
            (base + UPDATE) as *const c_void,
            update as *const c_void,
            ORIGINAL.as_ptr(),
        );
    }
    if ORIGINAL.load(Ordering::Acquire).is_null() {
        return None;
    }
    log("results update installed, visibility-02");
    Some(rx)
}

pub(super) fn live(now: u64) -> bool {
    let last = LAST_UPDATE.load(Ordering::Acquire);
    last != 0 && now.saturating_sub(last) <= MAX_GAP_MS
}

pub(super) fn note_early_combo() {
    EARLY.store(true, Ordering::Release);
}

#[derive(Clone, Copy, PartialEq)]
struct Stage {
    depth: i32,
    hidden: Option<bool>,
    stopped: u8,
}

unsafe fn pointer(addr: usize) -> Option<usize> {
    let p = (addr as *const usize).read_volatile();
    plausible(p).then_some(p)
}

unsafe fn stage(base: usize) -> Option<Stage> {
    // Same two loads as the game's stage hiding command. A stage can
    // have no current object. The manager still tracks nested hides.
    let manager = pointer(pointer(base + STAGE_SLOT)?)?;
    let current = ((manager + 0x148) as *const usize).read_volatile();
    let hidden = if current == 0 {
        None
    } else if plausible(current) {
        Some(((current + 0x3c5) as *const u8).read_volatile() != 0)
    } else {
        return None;
    };
    Some(Stage {
        depth: ((manager + 0x168) as *const i32).read_volatile(),
        hidden,
        stopped: ((manager + 0x178) as *const u8).read_volatile(),
    })
}

#[derive(Clone, Copy)]
struct Frame {
    object: usize,
    controller: usize,
    phase: u32,
    tick: u32,
    stage: Option<Stage>,
}

unsafe fn sample(base: usize, context: usize) -> Option<Frame> {
    let active = pointer(pointer(base + STATE_GLOBAL)?)?;
    if context != active {
        return None;
    }
    let object = pointer(active)?;
    if pointer(object)? != base + (TABLE_GHIDRA - GHIDRA_BASE)
        || !table_ok(base)
        || ((object + 0x128) as *const u64).read_volatile() != STATE_RESULT
        || !in_results()
    {
        return None;
    }
    let controller = pointer(pointer(base + PRESENTATION)? + 8)?;
    if ((controller + 0x350) as *const u8).read_volatile() != 0 {
        return None; // Smash has already requested a transition.
    }
    Some(Frame {
        object,
        controller,
        phase: word_at(controller, 0x340),
        tick: word_at(controller, 0x344),
        stage: stage(base),
    })
}

pub(super) struct Event {
    at: u64,
    age: u64,
    label: &'static str,
    frame: Frame,
}

impl Event {
    pub(super) fn write_log(self) {
        if DIAG && self.label == "results began" {
            unsafe {
                log_region_diff(self.label);
            }
        }
        let stage = match self.frame.stage {
            Some(s) => format!(
                "depth={} hidden={} stopped={}",
                s.depth,
                match s.hidden {
                    Some(true) => "1",
                    Some(false) => "0",
                    None => "absent",
                },
                s.stopped
            ),
            None => "stage unavailable".to_owned(),
        };
        log(&format!(
            "{} sampled={} ms age={} ms phase={} tick={} {}",
            self.label, self.at, self.age, self.frame.phase, self.frame.tick, stage
        ));
    }
}

struct Visit {
    start: u64,
    last: Frame,
    waiting: Option<u64>,
    fired: bool,
}

impl Visit {
    fn continues(&self, now: u64, f: Frame) -> bool {
        if f.controller != self.last.controller || f.object != self.last.object {
            return false;
        }
        if live(now) {
            return true;
        }
        // Loading the winner can take longer than the input freshness window.
        // Keep the start time only for consecutive ticks of that loading step.
        // Never carry an action across a stale update.
        !self.fired
            && self.waiting.is_none()
            && ACTION.load(Ordering::Acquire) == ACT_NONE
            && now.saturating_sub(LAST_UPDATE.load(Ordering::Acquire)) <= 1000
            && (self.last.phase, self.last.tick) == (8, 1)
            && (f.phase, f.tick) == (8, 2)
    }

    fn record(&self, now: u64, label: &'static str) {
        // No SD writes, formatting, or blocking sends on the update thread.
        if let Some(tx) = EVENTS.get() {
            let _ = tx.try_send(Event {
                at: now,
                age: now - self.start,
                label,
                frame: self.last,
            });
        }
    }
}

fn close_input() {
    RESULTS_SINCE.store(0, Ordering::Release);
    EARLY.store(false, Ordering::Release);
    ACTION.store(ACT_NONE, Ordering::Release);
    COMBO_PEND.store(0, Ordering::Relaxed);
    for slot in &PEND {
        slot.store(0, Ordering::Relaxed);
    }
}

// Return an action only once per presentation. Drop the visit lock before
// calling back into Smash, including if the game starts another transition.
fn consume(now: u64, frame: Option<Frame>) -> Option<u32> {
    let mut slot = VISIT.try_lock().ok()?;
    if let Some(v) = slot.as_ref() {
        if !frame.is_some_and(|f| v.continues(now, f)) {
            v.record(
                now,
                if v.waiting.is_some() {
                    "RESTART cancelled on exit"
                } else {
                    "results ended"
                },
            );
            close_input();
            *slot = None;
        }
    }
    let f = frame?;
    LAST_UPDATE.store(now, Ordering::Release);
    let visit = slot.get_or_insert_with(|| {
        close_input();
        let v = Visit {
            start: now,
            last: f,
            waiting: None,
            fired: false,
        };
        v.record(now, "results began");
        RESULTS_SINCE.store(now + 1, Ordering::Release);
        v
    });
    if visit.fired {
        return None;
    }
    let prev = std::mem::replace(&mut visit.last, f);
    if f.phase != prev.phase || f.stage != prev.stage {
        visit.record(now, "presentation");
    }
    if EARLY.swap(false, Ordering::AcqRel) {
        visit.record(now, "combo ignored before minimum");
    }
    let act = ACTION.load(Ordering::Acquire);
    if act == ACT_NONE {
        return None;
    }
    if now - visit.start < MIN_RESULTS_MS.load(Ordering::Relaxed) {
        ACTION.store(ACT_NONE, Ordering::Release);
        return None;
    }
    if act == ACT_RESTART {
        let first = *visit.waiting.get_or_insert(now);
        if now - first >= CANCEL_MS {
            visit.record(now, "RESTART cancelled after waiting");
            visit.waiting = None;
            ACTION.store(ACT_NONE, Ordering::Release);
            return None;
        }
        // The grey-stripe failure at phase 12, tick 28 had depth=0 and
        // hidden=0 but stopped=1. Let Smash resume the stage itself.
        if !f
            .stage
            .is_some_and(|s| s.stopped == 0 && s.depth == 0 && s.hidden == Some(false))
        {
            if first == now {
                let reason = if f.stage.is_some_and(|s| s.stopped != 0) {
                    "RESTART waiting for stage resume"
                } else {
                    "RESTART waiting for visibility"
                };
                visit.record(now, reason);
            }
            return None;
        }
    } else if act == ACT_REMATCH && SNAP_OK.load(Ordering::Acquire) != 1 {
        visit.record(now, "REMATCH no saved match request");
        ACTION.store(ACT_NONE, Ordering::Release);
        return None;
    }
    let label = match act {
        ACT_RESTART if visit.waiting != Some(now) => "RESTART released",
        ACT_RESTART => "RESTART immediate",
        ACT_REMATCH => "REMATCH",
        ACT_EXIT => "EXIT",
        _ => return None,
    };
    visit.record(now, label);
    visit.fired = true;
    visit.waiting = None;
    close_input();
    Some(act)
}

unsafe extern "C" fn update(context: usize) -> u32 {
    let orig = ORIGINAL.load(Ordering::Acquire);
    if orig.is_null() {
        return 1;
    }
    let run: unsafe extern "C" fn(usize) -> u32 = std::mem::transmute(orig);
    let status = run(context);
    let base = BASE_ADDR.load(Ordering::Acquire);
    let frame = if status == 1 {
        sample(base, context)
    } else {
        None
    };
    let now = now_ms();
    if let (Some(act), Some(f)) = (consume(now, frame), frame) {
        let index = if act == ACT_RESTART {
            RESTART_INDEX
        } else {
            EXIT_INDEX
        };
        let table = (base + (TABLE_GHIDRA - GHIDRA_BASE)) as *const usize;
        let call: unsafe extern "C" fn(usize, usize, usize, usize, usize, usize, usize, usize) =
            std::mem::transmute(table.add(index).read());
        if act == ACT_REMATCH {
            ARMED_UNTIL.store(now + 12001, Ordering::Release);
        }
        call(f.object, 0, 0, 0, 0, 0, 0, 0);
    }
    status
}
