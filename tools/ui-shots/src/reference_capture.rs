use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::png_file::{PictureRect, crop_png_file};
use crate::reference_probe::{REFERENCE_APP, REFERENCE_BUNDLE, readings_of_text};
use crate::ui_shot_error::UiShotError;
use crate::viewport_chrome_shots::{HEADER_TOOLTIP, VIEWPORT_HEADER};
use crate::viewport_popover_shots::{OBJECT_TYPES_VISIBILITY, TRANSFORM_ORIENTATIONS, TRANSFORM_PIVOT_POINT};
use crate::window_bar_shots::{STATUS_BAR, WORKSPACE_SIDEBAR};

pub const REFERENCE_PICTURE_NAME: &str = "reference.png";
pub const KEEP_REFERENCE_FLAG: &str = "--keep-reference";

const STAGE_SCRIPT_NAME: &str = "reference-stage.py";
const HANDOFF_NAME: &str = "reference-window.txt";
const PID_NAME: &str = "reference-pid.txt";
const OPEN_COMMAND: &str = "/usr/bin/open";
const SCREEN_CAPTURE_COMMAND: &str = "/usr/sbin/screencapture";
const KILL_COMMAND: &str = "/bin/kill";
const WINDOW_LEFT: &str = "0";
const WINDOW_BOTTOM: &str = "0";
const WINDOW_WIDTH: &str = "1280";
const WINDOW_HEIGHT: &str = "720";
const WAITED_STEPS: u32 = 60;
const STEP_MILLISECONDS: u64 = 500;
const STATUS_BAR_SHARE_OF_HEADER: f32 = 0.85;

const STAGE_SOURCE: &str = r#"import ctypes
import ctypes.util
import os

import bpy

HANDOFF = os.environ.get("MELYTH_REFERENCE_HANDOFF", "")
PID_PATH = os.environ.get("MELYTH_REFERENCE_PID", "")
PANEL = os.environ.get("MELYTH_REFERENCE_PANEL", "")
UTF8 = 0x08000100
SINT64 = 4
LIST_ALL = 0
STAGE_SECONDS = 1.0
SETTLE_SECONDS = 1.0
QUIT_SECONDS = 180.0

if PID_PATH:
    with open(PID_PATH, "w") as writing:
        writing.write(str(os.getpid()))


def core_libraries():
    foundation = ctypes.cdll.LoadLibrary(ctypes.util.find_library("CoreFoundation"))
    graphics = ctypes.cdll.LoadLibrary(ctypes.util.find_library("CoreGraphics"))
    foundation.CFArrayGetCount.restype = ctypes.c_long
    foundation.CFArrayGetCount.argtypes = [ctypes.c_void_p]
    foundation.CFArrayGetValueAtIndex.restype = ctypes.c_void_p
    foundation.CFArrayGetValueAtIndex.argtypes = [ctypes.c_void_p, ctypes.c_long]
    foundation.CFDictionaryGetValue.restype = ctypes.c_void_p
    foundation.CFDictionaryGetValue.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    foundation.CFStringCreateWithCString.restype = ctypes.c_void_p
    foundation.CFStringCreateWithCString.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_uint32]
    foundation.CFNumberGetValue.restype = ctypes.c_bool
    foundation.CFNumberGetValue.argtypes = [ctypes.c_void_p, ctypes.c_long, ctypes.c_void_p]
    graphics.CGWindowListCopyWindowInfo.restype = ctypes.c_void_p
    graphics.CGWindowListCopyWindowInfo.argtypes = [ctypes.c_uint32, ctypes.c_uint32]

    return foundation, graphics


def numbered(foundation, dictionary, key):
    wanted = foundation.CFStringCreateWithCString(None, key.encode("utf-8"), UTF8)
    found = foundation.CFDictionaryGetValue(dictionary, wanted)
    if not found:
        return None
    held = ctypes.c_longlong(0)
    if not foundation.CFNumberGetValue(found, SINT64, ctypes.byref(held)):
        return None

    return held.value


def window_number():
    foundation, graphics = core_libraries()
    listed = graphics.CGWindowListCopyWindowInfo(LIST_ALL, 0)
    if not listed:
        return None
    for index in range(foundation.CFArrayGetCount(listed)):
        entry = foundation.CFArrayGetValueAtIndex(listed, index)
        if numbered(foundation, entry, "kCGWindowOwnerPID") != os.getpid():
            continue
        if numbered(foundation, entry, "kCGWindowLayer") != 0:
            continue

        return numbered(foundation, entry, "kCGWindowNumber")

    return None


def view3d_area(screen):
    for area in screen.areas:
        if area.type == "VIEW_3D":
            return area

    return None


def open_panel(window, screen):
    if not PANEL:
        return "no panel asked"
    area = view3d_area(screen)
    if area is None:
        return "no VIEW_3D area"
    header = None
    for region in area.regions:
        if region.type == "HEADER":
            header = region
    try:
        with bpy.context.temp_override(window=window, area=area, region=header):
            bpy.ops.wm.call_panel(name=PANEL, keep_open=True)
    except Exception as refused:
        return "{}: {}".format(type(refused).__name__, refused)

    return "opened " + PANEL


def write_handoff():
    window = bpy.context.window_manager.windows[0]
    screen = window.screen
    area = view3d_area(screen)
    pixel_size = bpy.context.preferences.system.pixel_size
    lines = [
        ("pid", os.getpid()),
        ("window", window_number()),
        ("window_width_pixels", int(window.width * pixel_size)),
        ("window_height_pixels", int(window.height * pixel_size)),
        ("pixel_size", pixel_size),
    ]
    if area is not None:
        for region in area.regions:
            name = region.type.lower()
            lines.append(("region." + name + ".x", region.x))
            lines.append(("region." + name + ".y", region.y))
            lines.append(("region." + name + ".width", region.width))
            lines.append(("region." + name + ".height", region.height))
    lines.append(("staged", open_panel(window, screen)))
    with open(HANDOFF, "w") as writing:
        writing.write("\n".join("REF {} {}".format(key, said) for key, said in lines) + "\n")

    return None


def dismiss_splash():
    try:
        bpy.ops.wm.read_homefile(use_factory_startup=True)
    except Exception as refused:
        print("REF splash", type(refused).__name__, refused)
    bpy.app.timers.register(write_handoff, first_interval=SETTLE_SECONDS)

    return None


def quit_this_copy():
    bpy.ops.wm.quit_blender()

    return None


bpy.app.timers.register(dismiss_splash, first_interval=STAGE_SECONDS)
bpy.app.timers.register(quit_this_copy, first_interval=QUIT_SECONDS)
"#;

pub const BACKGROUND_HAS_NO_WINDOW: &str = "Run headless with -b, the reference draws no interface at all: bpy.ops.screen.screenshot and bpy.ops.screen.screenshot_area both fail their poll with \"context is incorrect\" even under a full context override of the window, screen and area, because there is no GHOST window to read pixels from. The pictures here therefore come from a windowed background copy, which is never fronted and never given focus.";

const NO_PIVOT_PANEL: &str = "The reference has no VIEW3D_PT_pivot_point panel: the probe reads panel.VIEW3D_PT_pivot_point.present = 0, because its header draws the pivot control as an icon-only enum property (blender/scripts/startup/bl_ui/space_view3d.py:733-734) whose menu the interface builds itself. bpy.ops.wm.call_panel has no panel name to be given and there is no menu class for bpy.ops.wm.call_menu either, so nothing can be opened in the background copy's window and there is no picture to capture. What was tried: the copy was launched and bpy.ops.wm.call_panel was called, which answered that the panel does not exist; the reference's only pivot menu class is VIEW3D_MT_pivot_pie (space_view3d.py:6151-6168), a pie menu on a shortcut, which is a different surface from the header's dropdown, so capturing it would be a picture of something else. The numbers below record the surface the reference's header really opens, and that Melyth opens another one.";
const NO_POINTER_TO_REST: &str = "A tooltip in the reference appears only while the pointer rests over a button: the window manager starts a timer from a real mouse position inside the window and builds the tip from it (blender/source/blender/editors/interface/regions/interface_region_tooltip.cc). Nothing in bpy opens a tooltip without that pointer, and moving the person's pointer or posting a synthetic mouse event is forbidden here, so the tooltip cannot be made to stand in the background copy's window. Launching the copy and looking for an operator that opens a tip was tried; the reference has none.";
const NO_SIDEBAR_SURFACE: &str = "The reference has no workspace sidebar, so there is no window of it to capture.";
const NO_CAPTURE_PLAN_YET: &str =
    "No capture plan is written for this piece yet, so its reference side is numbers against numbers.";

pub enum PictureSide {
    Captured(CapturedReference),
    NotCaptured { why: String },
    NoPlan { tried: String },
}

pub fn stored_picture_side(piece: &str, folder: &Path) -> PictureSide {
    if capture_plan_of(piece).is_none() {
        return PictureSide::NoPlan { tried: untried_reason(piece).to_owned() };
    }

    let picture = folder.join(REFERENCE_PICTURE_NAME);

    if picture.is_file() {
        return PictureSide::Captured(CapturedReference {
            picture,
            how: "kept from an earlier run, since the reference's own drawing does not change while Melyth's does"
                .to_owned(),
        });
    }

    PictureSide::NotCaptured {
        why: format!(
            "no {REFERENCE_PICTURE_NAME} is kept for this piece yet, so run it once without {}",
            KEEP_REFERENCE_FLAG
        ),
    }
}

pub fn picture_side(piece: &str, folder: &Path) -> PictureSide {
    if capture_plan_of(piece).is_none() {
        return PictureSide::NoPlan { tried: untried_reason(piece).to_owned() };
    }

    match captured_reference(piece, folder) {
        Ok(captured) => PictureSide::Captured(captured),
        Err(trouble) => PictureSide::NotCaptured { why: trouble.to_string() },
    }
}

fn untried_reason(piece: &str) -> &'static str {
    match piece {
        TRANSFORM_PIVOT_POINT => NO_PIVOT_PANEL,
        HEADER_TOOLTIP => NO_POINTER_TO_REST,
        WORKSPACE_SIDEBAR => NO_SIDEBAR_SURFACE,
        _ => NO_CAPTURE_PLAN_YET,
    }
}

pub enum CapturePlan {
    WholeWindow { panel: &'static str, shows: &'static str },
    HeaderRegion,
    StatusBarStrip,
}

pub struct CapturedReference {
    pub picture: PathBuf,
    pub how: String,
}

pub fn capture_plan_of(piece: &str) -> Option<CapturePlan> {
    match piece {
        VIEWPORT_HEADER => Some(CapturePlan::HeaderRegion),
        STATUS_BAR => Some(CapturePlan::StatusBarStrip),
        TRANSFORM_ORIENTATIONS => Some(CapturePlan::WholeWindow {
            panel: "VIEW3D_PT_transform_orientations",
            shows: "the Transform Orientations popover, open in the window",
        }),
        OBJECT_TYPES_VISIBILITY => Some(CapturePlan::WholeWindow {
            panel: "VIEW3D_PT_object_type_visibility",
            shows: "the Selectability & Visibility popover, open in the window",
        }),
        _ => None,
    }
}

fn panel_of(plan: &CapturePlan) -> &'static str {
    match plan {
        CapturePlan::WholeWindow { panel, .. } => panel,
        CapturePlan::HeaderRegion | CapturePlan::StatusBarStrip => "",
    }
}

fn number(handoff: &BTreeMap<String, String>, key: &str) -> Option<f32> {
    handoff.get(key).and_then(|said| said.parse().ok())
}

fn quit_the_copy(pid: &str) {
    let _quit = Command::new(KILL_COMMAND).arg(pid).status();
}

fn waited_handoff(handoff_path: &Path) -> Option<BTreeMap<String, String>> {
    for _step in 0..WAITED_STEPS {
        if let Ok(written) = std::fs::read_to_string(handoff_path) {
            let readings = readings_of_text(&written);

            if readings.contains_key("staged") {
                return Some(readings);
            }
        }

        std::thread::sleep(Duration::from_millis(STEP_MILLISECONDS));
    }

    None
}

fn launched_copy(folder: &Path, plan: &CapturePlan) -> Result<(PathBuf, PathBuf), UiShotError> {
    let app = Path::new(REFERENCE_APP);

    if !app.is_file() {
        return Err(UiShotError::MissingReferenceApp { path: app.to_owned() });
    }

    let script_path = folder.join(STAGE_SCRIPT_NAME);
    let handoff_path = folder.join(HANDOFF_NAME);
    let pid_path = folder.join(PID_NAME);

    let _forget = std::fs::remove_file(&handoff_path);
    let _forget_pid = std::fs::remove_file(&pid_path);

    std::fs::write(&script_path, STAGE_SOURCE)
        .map_err(|source| UiShotError::UnwritableProbe { path: script_path.clone(), source })?;

    let opened = Command::new(OPEN_COMMAND)
        .args(["-g", "-F", "-n", REFERENCE_BUNDLE, "--args", "--factory-startup", "--no-window-focus", "-p"])
        .args([WINDOW_LEFT, WINDOW_BOTTOM, WINDOW_WIDTH, WINDOW_HEIGHT, "--python"])
        .arg(&script_path)
        .env("MELYTH_REFERENCE_HANDOFF", &handoff_path)
        .env("MELYTH_REFERENCE_PID", &pid_path)
        .env("MELYTH_REFERENCE_PANEL", panel_of(plan))
        .status()
        .map_err(|source| UiShotError::UnrunnableReference { path: app.to_owned(), source })?;

    if !opened.success() {
        return Err(UiShotError::UnopenedReference { status: opened.to_string() });
    }

    Ok((handoff_path, pid_path))
}

fn cropped_to_plan(
    plan: &CapturePlan,
    picture: &Path,
    handoff: &BTreeMap<String, String>,
) -> Result<Option<String>, UiShotError> {
    let window_height_pixels = number(handoff, "window_height_pixels").unwrap_or_default();

    match plan {
        CapturePlan::WholeWindow { shows, .. } => Ok(Some((*shows).to_owned())),
        CapturePlan::HeaderRegion => {
            let left = number(handoff, "region.header.x").unwrap_or_default();
            let bottom = number(handoff, "region.header.y").unwrap_or_default();
            let width = number(handoff, "region.header.width").unwrap_or_default();
            let height = number(handoff, "region.header.height").unwrap_or_default();

            if width <= 0.0 || height <= 0.0 || window_height_pixels <= 0.0 {
                return Ok(None);
            }

            let rect = PictureRect {
                left_pixels: left as u32,
                top_pixels: (window_height_pixels - bottom - height) as u32,
                width_pixels: width as u32,
                height_pixels: height as u32,
            };

            crop_png_file(picture, rect, window_height_pixels as u32)?;

            Ok(Some(format!(
                "the VIEW_3D header region the reference reports at {width} x {height} pixels, cropped out of the window capture"
            )))
        }
        CapturePlan::StatusBarStrip => {
            let header_height = number(handoff, "region.header.height").unwrap_or_default();
            let strip = (STATUS_BAR_SHARE_OF_HEADER * header_height).floor();

            if strip <= 0.0 || window_height_pixels <= 0.0 {
                return Ok(None);
            }

            let rect = PictureRect {
                left_pixels: 0,
                top_pixels: (window_height_pixels - strip) as u32,
                width_pixels: u32::MAX,
                height_pixels: strip as u32,
            };

            crop_png_file(picture, rect, window_height_pixels as u32)?;

            Ok(Some(format!(
                "the status bar strip, the bottom {strip} pixels of the window, cropped out of the window capture"
            )))
        }
    }
}

pub fn captured_reference(piece: &str, folder: &Path) -> Result<CapturedReference, UiShotError> {
    let plan = capture_plan_of(piece).ok_or_else(|| UiShotError::NoCapturePlan { piece: piece.to_owned() })?;
    let (handoff_path, pid_path) = launched_copy(folder, &plan)?;
    let Some(handoff) = waited_handoff(&handoff_path) else {
        if let Ok(pid) = std::fs::read_to_string(&pid_path) {
            quit_the_copy(pid.trim());
        }

        return Err(UiShotError::SilentReferenceWindow { path: handoff_path });
    };

    let pid = handoff.get("pid").cloned().unwrap_or_default();
    let window = handoff.get("window").cloned().unwrap_or_default();
    let staged = handoff.get("staged").cloned().unwrap_or_default();

    if window.is_empty() || window == "None" {
        quit_the_copy(&pid);

        return Err(UiShotError::NoReferenceWindow { staged });
    }

    let picture = folder.join(REFERENCE_PICTURE_NAME);
    let captured = Command::new(SCREEN_CAPTURE_COMMAND)
        .args(["-l", window.as_str(), "-x", "-o"])
        .arg(&picture)
        .status()
        .map_err(|source| UiShotError::UnrunnableCapture { source })?;

    quit_the_copy(&pid);

    if !captured.success() {
        return Err(UiShotError::UncapturedWindow { window, status: captured.to_string() });
    }

    let cropped = cropped_to_plan(&plan, &picture, &handoff)?;
    let shows = cropped.unwrap_or_else(|| "the whole window".to_owned());

    Ok(CapturedReference {
        picture,
        how: format!(
            "a background copy of the reference, launched with `open -g -F -n` and `--factory-startup --no-window-focus -p {WINDOW_LEFT} {WINDOW_BOTTOM} {WINDOW_WIDTH} {WINDOW_HEIGHT}`, never fronted and never given focus, captured by window id with `screencapture -l <id> -x -o` and quit by its own pid. The picture shows {shows}. Staging said: {staged}"
        ),
    })
}
