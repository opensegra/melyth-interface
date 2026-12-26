use std::cell::RefCell;
use std::ptr::NonNull;
use std::rc::Rc;
use std::time::Instant;

use block2::RcBlock;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface::render_interface_region::retained_window::{RegionAlpha, RetainedWindow};
use melyth_interface::screen::melyth_screen_tree::screen_tree_of_area_node;
use melyth_interface::screen::screen_area_tree::ScreenAreaTree;
use melyth_render::renderer_core_viewport_new::gpu::shared_context;
use melyth_screen_values::editor_area_state::workspace_layout_store::WorkspaceLayoutStore;
use melyth_screen_values::workspace::Workspace;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationWillTerminateNotification, NSEvent, NSEventMask};
use objc2_foundation::{
    NSDate, NSDefaultRunLoopMode, NSNotification, NSNotificationCenter, NSRunLoop, NSRunLoopCommonModes, NSTimer,
};

use crate::host_chrome::chrome_of;
use crate::host_error::HostError;
use crate::host_facts::facts_of;
use crate::host_menu_bar::placed_main_menu_bar;
use crate::host_quit_requests::HostQuitRequests;
use crate::host_region_events::region_events_at;
use crate::host_turn::HostTurn;
use crate::host_viewport_layers::ViewportLayers;
use crate::host_window::HostWindow;
use crate::interface_session::InterfaceSession;
use crate::interface_session::session_recovery::recovery_folder;
use crate::interface_style::{icon_sets_folder, install_icon_sets_in};
use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_foundation::part_workers::prepare_parts_off_thread;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 800.0;
const PIXELS_PER_POINT: f32 = 2.0;
const WAIT_SECONDS: f64 = 0.05;
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const WINDOW_POINTS_ARGUMENT: &str = "-windowPoints";

pub fn shown_workspaces() -> Vec<(String, ScreenAreaTree, bool)> {
    workspace_screens(Workspace::blender())
}

pub fn workspace_screens(workspaces: &[Workspace]) -> Vec<(String, ScreenAreaTree, bool)> {
    let store = WorkspaceLayoutStore::default();

    workspaces
        .iter()
        .filter_map(|workspace| {
            let layout = workspace.default_layout.as_ref()?;
            let tree = screen_tree_of_area_node(layout)?;

            Some((workspace.id.clone(), tree, store.uses_inspector(&workspace.id)))
        })
        .collect()
}

fn asked_window_points() -> (f32, f32) {
    let arguments: Vec<String> = std::env::args().collect();
    let asked = arguments
        .iter()
        .position(|argument| argument == WINDOW_POINTS_ARGUMENT)
        .and_then(|at| arguments.get(at + 1))
        .and_then(|size| size.split_once('x'))
        .and_then(|(width, height)| Some((width.parse::<f32>().ok()?, height.parse::<f32>().ok()?)));

    asked.unwrap_or((WIDTH_POINTS, HEIGHT_POINTS))
}

fn region_events_of(event: &NSEvent, window: &HostWindow, main: MainThreadMarker) -> Vec<RegionEvent> {
    let measured_in_window = event.window(main).is_some();

    region_events_at(event, window.point_in_view(event.locationInWindow(), measured_in_window))
}

pub fn opened_window(seconds: Option<f64>) -> Result<(), HostError> {
    let main = MainThreadMarker::new().ok_or(HostError::NotTheMainThread)?;
    let application = NSApplication::sharedApplication(main);
    let traces = std::env::var_os("MELYTH_HOST_TRACE").is_some();

    let _menu_choices = placed_main_menu_bar(main);

    let (asked_width_points, asked_height_points) = asked_window_points();
    let window = HostWindow::opened_in_background(
        "Melyth",
        space_colours(SpaceKind::TopBar).header,
        asked_width_points,
        asked_height_points,
        PIXELS_PER_POINT,
    )?;
    let _quit_requests = HostQuitRequests::answering(&application, window.native_window(), main);
    let (width_points, height_points) = window.size_points();
    let context = shared_context().ok_or(HostError::NoGpu)?;
    let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(window.layer_pointer());
    let drawn = unsafe { context.instance.create_surface_unsafe(target) }.map_err(|_| HostError::NoSurface)?;
    let surface = RetainedWindow::with_alpha(
        drawn,
        width_points,
        height_points,
        PIXELS_PER_POINT,
        INTERFACE_FONT_BYTES,
        RegionAlpha::PostMultiplied,
    )
    .ok_or(HostError::NoPainter)?;

    prepare_parts_off_thread();

    let mut session = InterfaceSession::started(surface, width_points, height_points, PIXELS_PER_POINT)?;

    if let Some(folder) = icon_sets_folder() {
        for refusal in install_icon_sets_in(&folder) {
            println!("{refusal}");
        }
    }

    if let Some(folder) = recovery_folder() {
        session.keep_recovery_files_in(&folder);
    }

    session.load_saved_keymap_presets();
    session.load_saved_preferences();
    session.load_saved_presets();

    session.open_with_chosen_interface(&std::env::args().collect::<Vec<String>>())?;

    let workspaces = workspace_screens(session.interface_style().workspaces());
    let opened = workspaces.first().map_or("layout", |(id, _, _)| id.as_str()).to_owned();

    session.show_workspace(&opened, None);
    session.set_chrome(chrome_of(&WorkspaceLayoutStore::default(), &opened, false));
    session.open_file_of_arguments(&std::env::args().collect::<Vec<String>>());

    let control_directory = std::env::var_os("MELYTH_CONTROL_DIRECTORY")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("melyth-control"));

    if let Err(error) = session.start_control(&control_directory) {
        println!("the control server did not start at {}: {error}", control_directory.display());
    } else {
        println!("control at {}", control_directory.display());
    }

    let held = ModifierFlags::NONE;

    session.set_facts(facts_of(
        session.interface_style().workspaces(),
        (session.hovered_family(), session.pointer_place()),
        session.shown_viewport_mode(),
        session.active_tool().as_deref(),
        held,
    ));
    session.refreshed_areas();
    session.composed_items();

    if std::env::var_os("MELYTH_HOST_NO_SPLASH").is_none() {
        session.open_splash();
    }

    let mut viewport_layers = ViewportLayers::none(PIXELS_PER_POINT);
    let bound = viewport_layers.synced(&window, &mut session, context);

    if traces {
        println!("bound {} viewport layers: {:?}", bound.len(), viewport_layers.areas());
    }

    if std::env::var_os("MELYTH_HOST_NO_INTERFACE").is_some() {
        window.hide_interface();
    }

    window.shown();
    application.unhideWithoutActivation();
    println!(
        "the window is {width_points} by {height_points} points, number {}, hosting its layer: {}",
        window.number(),
        window.hosts_its_layer()
    );

    let opened = Instant::now();
    let turn =
        Rc::new(RefCell::new(HostTurn::started(window, session, viewport_layers, context, PIXELS_PER_POINT, traces)));
    let ticking = Rc::clone(&turn);
    let ticked = RcBlock::new(move |_timer: NonNull<NSTimer>| {
        let Ok(mut turn) = ticking.try_borrow_mut() else { return };

        if let Err(error) = turn.ran() {
            println!("a turn inside a tracking loop failed: {error}");
        }
    });
    let timer = unsafe { NSTimer::timerWithTimeInterval_repeats_block(FRAME_SECONDS, true, &ticked) };

    unsafe { NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };

    let quitting = Rc::clone(&turn);
    let kept = RcBlock::new(move |_note: NonNull<NSNotification>| {
        if let Ok(mut turn) = quitting.try_borrow_mut() {
            turn.keep_session_on_quit();
        }
    });
    let quit_observer = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(NSApplicationWillTerminateNotification),
            None,
            None,
            &kept,
        )
    };

    loop {
        let waiting = match (turn.borrow().needs_paint(), turn.borrow().waits_for_a_frame()) {
            (true, _) => NSDate::distantPast(),
            (false, true) => NSDate::dateWithTimeIntervalSinceNow(FRAME_SECONDS),
            (false, false) => NSDate::dateWithTimeIntervalSinceNow(WAIT_SECONDS),
        };

        while let Some(event) = unsafe {
            application.nextEventMatchingMask_untilDate_inMode_dequeue(
                NSEventMask::Any,
                Some(&waiting),
                NSDefaultRunLoopMode,
                true,
            )
        } {
            {
                let mut taken = turn.borrow_mut();
                let regions = region_events_of(&event, &taken.window, main);

                taken.took(&event, main, regions);
            }

            application.sendEvent(&event);
        }

        turn.borrow_mut().ran()?;

        if turn.borrow().closed_by_hand() {
            break;
        }

        if seconds.is_some_and(|limit| opened.elapsed().as_secs_f64() >= limit) {
            break;
        }
    }

    timer.invalidate();
    unsafe { NSNotificationCenter::defaultCenter().removeObserver(quit_observer.as_ref()) };
    turn.borrow_mut().keep_session_on_quit();
    println!("painted {} frames in {:.1} s", turn.borrow().painted_frames(), opened.elapsed().as_secs_f64());

    Ok(())
}
