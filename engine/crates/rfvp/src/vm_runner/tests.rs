use crate::rfvp_audio::{AudioManager, CommandBackend};
use crate::script::context::ThreadState;
use crate::script::parser::{Parser, Syscall};
use crate::subsystem::resources::thread_manager::ThreadManager;
use crate::subsystem::world::GameData;
use crate::vm_runner::VmRunner;
use std::sync::Arc;

// Scheduler tests only need to record audio commands. Opening a Windows output
// device makes unrelated VM tests depend on the runner's audio configuration.
fn test_game() -> GameData {
    let audio = AudioManager::with_backend(Box::new(CommandBackend::new()));
    GameData::with_audio_manager(Arc::new(audio))
}

#[test]
fn gallery_rand_is_an_integer_for_script_modulo() {
    use crate::script::{vm_mod, Variant, VmSyscall};

    let mut game = test_game();
    for size in [1, 2, 5, 6, 70, 100, 550, 750] {
        let n = game.do_syscall("Rand", vec![]).unwrap();
        assert!(matches!(n, Variant::Int(0..=32767)));
        let index = vm_mod(n, Variant::Int(size)).as_int().unwrap();
        assert!((0..size).contains(&index));
    }
}

// FVP_TEST_SHUFFLE_HCB is a path list of local scripts. Execute just the
// picker with synthetic unlock flags, never audio or save syscalls.
#[test]
#[ignore = "requires local FAVORITE HD HCBs"]
fn gallery_shuffle_returns_an_unlocked_track() {
    use crate::script::{context::Context, global::GLOBAL, parser::Nls, Table, Variant};

    let paths = std::env::var_os("FVP_TEST_SHUFFLE_HCB").unwrap();
    let mut game = test_game();
    for path in std::env::split_paths(&paths) {
        let mut p = Parser::new(&path, Nls::GBK).unwrap();
        let rand = (0..p.syscall_count)
            .find(|&id| {
                p.get_syscall(id)
                    .is_some_and(|s| s.name == "Rand" && s.args == 0)
            })
            .unwrap();
        // Both shuffle branches use Rand() % count as the unlock table index.
        let code = &p.buffer[..p.get_sys_desc_offset() as usize];
        let sites: Vec<_> = code
            .windows(15)
            .enumerate()
            .filter_map(|(i, w)| {
                (w[0] == 3
                    && w[1..3] == rand.to_le_bytes()
                    && w[3..5] == [20, 15]
                    && w[7..13] == [30, 22, 1, 16, 1, 17])
                .then_some(i)
            })
            .collect();
        assert_eq!(sites.len(), 2, "{path:?}");
        let entry = code[..sites[0]]
            .windows(7)
            .rposition(|w| w == [1, 0, 3, 12, 0, 22, 0])
            .unwrap();
        let count = p.read_u16(sites[0] + 5).unwrap();
        let unlocked = p.read_u16(sites[0] + 13).unwrap();
        let original = std::mem::take(&mut *GLOBAL.lock().unwrap());
        for n in [1, 2, 5, 6, 8] {
            let mut tracks = Table::new();
            for i in 0..n {
                tracks.insert(i as u32, Variant::True);
            }
            let mut recent = Table::new();
            for i in 1..5 {
                recent.insert(i as u32, Variant::Int(i + 1));
            }
            {
                let mut g = GLOBAL.lock().unwrap();
                g.init_with(
                    p.get_non_volatile_global_count(),
                    p.get_volatile_global_count(),
                );
                g.set(count, Variant::Int(8));
                g.set(count + 4, Variant::Int(1)); // current, recorded at recent[0]
                g.set(count + 6, Variant::Int(0));
                g.set(count + 7, Variant::Table(recent));
                g.set(unlocked, Variant::Table(tracks));
            }
            let mut ctx = Context::new(entry as u32, 0);
            for _ in 0..20000 {
                if ctx.should_exit_now() {
                    break;
                }
                if p.read_u8(ctx.get_pc()).unwrap() == 3 {
                    assert_eq!(p.read_u16(ctx.get_pc() + 1).unwrap(), rand);
                }
                ctx.dispatch_opcode(&mut game, &mut p).unwrap();
            }
            assert!(ctx.should_exit_now(), "{path:?}: shuffle stalled at n={n}");
            let picked = ctx.capture_snapshot_v1().return_value.as_int().unwrap();
            let first = if n > 5 { 6 } else { n.min(2) };
            assert!(
                (first..=n).contains(&picked),
                "{path:?}: n={n}, picked={picked}"
            );
        }
        *GLOBAL.lock().unwrap() = original;
        println!("Shuffle picker passed for {path:?}");
    }
}

fn parser(bytes: Vec<u8>) -> Parser {
    let mut parser = Parser::default();
    parser.buffer = Arc::new(bytes);
    for (id, name, args) in [(0, "ThreadNext", 0), (1, "ThreadExit", 1)] {
        parser.syscalls.insert(
            id,
            Syscall {
                args,
                name: name.into(),
            },
        );
    }
    parser
}

#[test]
fn stopping_gallery_helpers_does_not_split_a_frame() {
    // The gallery may stop the same helper twice before it starts the fade.
    // Both ThreadExit(11) calls must finish before the first ThreadNext.
    let mut parser = parser(vec![12, 11, 3, 1, 0, 12, 11, 3, 1, 0, 3, 0, 0]);
    let mut runner = VmRunner::new(ThreadManager::new());
    runner.start_main(0);
    runner.thread_manager_mut().thread_start(11, 10);
    let mut game = test_game();
    runner.tick(&mut game, &mut parser, 16).unwrap();
    assert_eq!(runner.thread_manager().contexts[0].get_pc(), 13);
    assert_eq!(
        runner.thread_manager().get_context_status(11),
        ThreadState::CONTEXT_STATUS_NONE
    );
}

#[test]
fn exiting_self_or_main_stops_the_caller() {
    for target in [1, 0] {
        // Main yields, then thread 1 exits itself or shuts down all threads.
        let mut parser = parser(vec![3, 0, 0, 12, target, 3, 1, 0]);
        let mut runner = VmRunner::new(ThreadManager::new());
        runner.start_main(0);
        runner.thread_manager_mut().thread_start(1, 3);
        let mut game = test_game();
        runner.tick(&mut game, &mut parser, 16).unwrap();
        assert_eq!(
            runner.thread_manager().get_context_status(1),
            ThreadState::CONTEXT_STATUS_NONE
        );
        assert_eq!(runner.thread_manager().contexts[1].get_pc(), 0);
        assert_eq!(
            runner.thread_manager().contexts[0].get_pc(),
            if target == 0 { 0 } else { 3 }
        );
    }
}

#[test]
fn text_completion_does_not_resurrect_an_exited_coroutine() {
    // Context zero exits the text-preview coroutine, then yields each frame.
    let mut parser = parser(vec![12, 15, 3, 1, 0, 3, 0, 0, 3, 0, 0]);
    let mut runner = VmRunner::new(ThreadManager::new());
    runner.start_main(0);
    runner.thread_manager_mut().thread_start(15, 5);
    runner
        .thread_manager_mut()
        .set_context_status(15, ThreadState::CONTEXT_STATUS_TEXT);
    let mut game = test_game();
    game.motion_manager.text_manager.arm_sync_print_wait(0, 15);
    runner.tick(&mut game, &mut parser, 16).unwrap();
    assert_eq!(
        runner.thread_manager().get_context_status(15),
        ThreadState::CONTEXT_STATUS_NONE
    );
    assert!(game
        .motion_manager
        .text_manager
        .collect_completed_sync_print_waiters()
        .is_empty());
    // A completion already in transit cannot turn the cleared PC into runnable code.
    game.thread_wrapper.thread_text_resume(15);
    runner.tick(&mut game, &mut parser, 16).unwrap();
    assert_eq!(
        runner.thread_manager().get_context_status(15),
        ThreadState::CONTEXT_STATUS_NONE
    );
}

#[test]
fn text_completion_only_releases_text_wait() {
    let mut parser = parser(vec![3, 0, 0]);
    let mut runner = VmRunner::new(ThreadManager::new());
    let mut game = test_game();
    for (id, state) in [
        (1, ThreadState::CONTEXT_STATUS_TEXT),
        (2, ThreadState::CONTEXT_STATUS_SLEEP),
    ] {
        runner.thread_manager_mut().thread_start(id, 0);
        runner.thread_manager_mut().set_context_status(id, state);
        runner
            .thread_manager_mut()
            .set_context_sleeping_time(id, 100);
        game.thread_wrapper.thread_text_resume(id);
    }
    runner.tick(&mut game, &mut parser, 16).unwrap();
    assert_eq!(runner.thread_manager().contexts[1].get_pc(), 3);
    assert_eq!(
        runner.thread_manager().get_context_status(2),
        ThreadState::CONTEXT_STATUS_SLEEP
    );
    assert_eq!(runner.thread_manager().contexts[2].get_pc(), 0);
}

#[test]
fn coroutine_restart_cancels_previous_text_waiters() {
    let mut parser = parser(vec![3, 0, 0]);
    let mut runner = VmRunner::new(ThreadManager::new());
    runner.start_main(0);
    let mut game = test_game();
    game.motion_manager.text_manager.arm_sync_print_wait(0, 15);
    game.motion_manager.text_manager.arm_sync_print_wait(1, 16);
    game.thread_wrapper.thread_start(15, 0);
    runner.tick(&mut game, &mut parser, 16).unwrap();
    assert_eq!(
        game.motion_manager
            .text_manager
            .collect_completed_sync_print_waiters(),
        vec![16]
    );
}
