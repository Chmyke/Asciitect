//! The browser's backup copy of the drawing, by the rules of the desktop's (`recovery.rs`).
//! Every `INTERVAL` seconds a drawing with unsaved changes is copied, if it changed since its
//! last copy. A drawing with nothing left to save loses its copy at once, not at the next check,
//! so that a tab closed right after a download leaves no stale copy behind. The copies of tabs
//! now gone are offered once, when the page opens. Only the timing and these rules live here:
//! where a copy is kept, and what happens when it cannot be, is the `Browser`'s.

use asciitect_io::write_project;

use super::{Browser, EarlierBackup};
use crate::editor::Editor;

/// Seconds between two copies of a changed drawing: the desktop's rhythm.
pub const INTERVAL: f64 = 10.0;

/// What this tab knows of its own copy and of the copies it was offered.
#[derive(Debug)]
pub struct OnlineBackup {
    /// The revision of the drawing whose text the copy is believed to hold: `None` when unknown,
    /// or once the browser says, at a check, that it could not keep the last copy it was given.
    stored: Option<u64>,
    /// Whether a copy may be there: one was kept or taken since the drawing last had nothing to
    /// save. It spares the browser a removal at every frame of an untouched drawing.
    holds: bool,
    /// Whether the earlier copies were offered, or looked for and none found.
    offered: bool,
    /// The time, in seconds, of the next check.
    next_at: f64,
}

impl Default for OnlineBackup {
    fn default() -> Self {
        Self {
            stored: None,
            holds: false,
            offered: false,
            next_at: INTERVAL,
        }
    }
}

impl OnlineBackup {
    /// Called every frame with the time in seconds. A drawing with nothing to save loses its copy
    /// now; at each check, a drawing with unsaved changes is copied unless the copy already holds
    /// this revision. Returns the seconds until the next check.
    pub fn tick(&mut self, now: f64, editor: &Editor, browser: &dyn Browser) -> f64 {
        // Every frame, not only at a check: a document that was opened or made new, or a drawing
        // downloaded, is not modified, and whatever the copy held belongs to the drawing before.
        // This is also why nothing else needs to know when the document is replaced.
        if !editor.is_modified() {
            self.stored = None;
            if self.holds {
                browser.drop_backup();
                self.holds = false;
            }
        }
        if now < self.next_at {
            return self.next_at - now;
        }
        self.next_at = now + INTERVAL;
        // The browser keeps a copy later than the call that gave it: its refusal is not known when
        // `store_backup` returns, nor when `adopt_backup` does for a copy taken over (`recovered`).
        // So it is read here, a check later, and a copy the browser refused is tried again, as on
        // the desktop, whether or not the drawing changed.
        if browser.backup_problem().is_some() {
            self.stored = None;
        }
        if editor.is_modified() && self.stored != Some(editor.session.revision()) {
            browser.store_backup(&write_project(&editor.session.committed_snapshot()));
            // An older copy may still be there after a refusal, so one may be held either way.
            self.holds = true;
            self.stored = Some(editor.session.revision());
        }
        INTERVAL
    }

    /// The earlier copies to offer, once: the browser's list as it is when first asked, `None`
    /// when it is empty or has been given already.
    pub fn take_offer(&mut self, browser: &dyn Browser) -> Option<Vec<EarlierBackup>> {
        if std::mem::replace(&mut self.offered, true) {
            return None;
        }
        let backups = browser.earlier_backups();
        (!backups.is_empty()).then_some(backups)
    }

    /// The window now shows `editor`, read from an earlier copy that the browser made this tab's:
    /// the copy already holds it, unless the browser says at the next check that it could not
    /// take it over (see `tick`).
    pub fn recovered(&mut self, editor: &Editor) {
        self.stored = Some(editor.session.revision());
        self.holds = true;
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::path::PathBuf;

    use super::*;
    use crate::browser::{Arrival, FileKind};

    /// A browser that only remembers what the backup asked of it.
    #[derive(Default)]
    struct Remembering {
        earlier: Vec<EarlierBackup>,
        listings: Cell<usize>,
        stored: RefCell<Vec<String>>,
        dropped: Cell<usize>,
        problem: RefCell<Option<String>>,
    }

    impl Browser for Remembering {
        fn request_file(&self, _kind: FileKind) {}

        fn take_arrival(&self) -> Option<Arrival> {
            None
        }

        fn arm_paste(&self) {}

        fn disarm_paste(&self) {}

        fn download(&self, _name: &str, _bytes: &[u8]) -> Result<(), String> {
            Ok(())
        }

        fn read_preferences(&self) -> Option<String> {
            None
        }

        fn write_preferences(&self, _text: &str) -> bool {
            false
        }

        fn warn_before_leaving(&self, _warn: bool) {}

        fn earlier_backups(&self) -> Vec<EarlierBackup> {
            self.listings.set(self.listings.get() + 1);
            self.earlier.clone()
        }

        fn earlier_backup_text(&self, _id: &str) -> Option<String> {
            None
        }

        fn store_backup(&self, text: &str) {
            self.stored.borrow_mut().push(text.to_owned());
        }

        fn adopt_backup(&self, _id: &str) {}

        fn drop_backup(&self) {
            self.dropped.set(self.dropped.get() + 1);
        }

        fn discard_backups(&self, _ids: &[String]) {}

        fn backup_problem(&self) -> Option<String> {
            self.problem.borrow().clone()
        }
    }

    impl Remembering {
        fn stores(&self) -> usize {
            self.stored.borrow().len()
        }

        /// The browser's answer to a copy it was given, as the page gives it: after `store_backup`
        /// returned. The test raises it between two calls of `tick`.
        fn refuse(&self, why: &str) {
            *self.problem.borrow_mut() = Some(why.to_owned());
        }

        /// The browser kept the copy it was last given: no problem remains.
        fn keep(&self) {
            *self.problem.borrow_mut() = None;
        }
    }

    /// A drawing with one cell drawn at `(x, 0)`: it has unsaved changes.
    fn drawn(x: i32) -> Editor {
        let mut editor = Editor::blank(6, 2).unwrap();
        draw(&mut editor, x);
        editor
    }

    fn draw(editor: &mut Editor, x: i32) {
        editor.session.pointer_down(x, 0);
        editor.session.pointer_up(x, 0);
    }

    fn saved(mut editor: Editor) -> Editor {
        editor.mark_saved(PathBuf::from("done.asciitect"));
        editor
    }

    #[test]
    fn the_rhythm_is_ten_seconds() {
        assert_eq!(INTERVAL, 10.0);
    }

    #[test]
    fn a_drawing_with_changes_is_copied_at_the_first_check_and_not_before() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let editor = drawn(1);
        for now in [0.0, 1.0, INTERVAL - 0.01] {
            backup.tick(now, &editor, &browser);
            assert_eq!(browser.stores(), 0, "at {now} s");
        }
        backup.tick(INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 1);
    }

    #[test]
    fn the_copy_is_the_text_the_desktop_writes() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let editor = drawn(1);
        backup.tick(INTERVAL, &editor, &browser);
        assert_eq!(
            browser.stored.borrow()[0],
            write_project(&editor.session.committed_snapshot())
        );
    }

    #[test]
    fn a_drawing_is_copied_again_only_when_it_changed() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let mut editor = drawn(1);
        backup.tick(INTERVAL, &editor, &browser);
        backup.tick(2.0 * INTERVAL, &editor, &browser);
        backup.tick(3.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 1, "unchanged: left alone");
        draw(&mut editor, 2);
        backup.tick(3.0 * INTERVAL + 1.0, &editor, &browser);
        assert_eq!(browser.stores(), 1, "changed, but no check is due");
        backup.tick(4.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 2);
        assert_eq!(
            browser.stored.borrow()[1],
            write_project(&editor.session.committed_snapshot())
        );
    }

    #[test]
    fn a_check_is_ten_seconds_after_the_one_before_and_the_wait_says_so() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let mut editor = drawn(1);
        assert_eq!(backup.tick(3.0, &editor, &browser), INTERVAL - 3.0);
        assert_eq!(backup.tick(INTERVAL + 2.0, &editor, &browser), INTERVAL);
        draw(&mut editor, 2);
        // The check came late, at 12 s: the next one is at 22 s, not at 20 s.
        assert_eq!(backup.tick(20.0, &editor, &browser), 2.0);
        assert_eq!(browser.stores(), 1);
        backup.tick(22.0, &editor, &browser);
        assert_eq!(browser.stores(), 2);
    }

    #[test]
    fn a_drawing_with_nothing_to_save_loses_its_copy_at_once() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let editor = drawn(1);
        backup.tick(INTERVAL, &editor, &browser);
        assert_eq!(browser.dropped.get(), 0);
        // Downloaded a moment later, long before the next check.
        let editor = saved(editor);
        backup.tick(INTERVAL + 0.1, &editor, &browser);
        assert_eq!(browser.dropped.get(), 1);
        // The copy is gone: it is not removed again at every frame.
        backup.tick(INTERVAL + 0.2, &editor, &browser);
        backup.tick(2.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.dropped.get(), 1);
        assert_eq!(browser.stores(), 1, "and nothing is copied");
    }

    #[test]
    fn a_drawing_that_was_never_copied_has_no_copy_to_remove() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let editor = Editor::blank(4, 2).unwrap();
        for now in [0.0, 5.0, INTERVAL, 3.0 * INTERVAL] {
            backup.tick(now, &editor, &browser);
        }
        assert_eq!((browser.stores(), browser.dropped.get()), (0, 0));
    }

    #[test]
    fn a_new_drawing_does_not_inherit_what_the_one_before_had_copied() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let editor = drawn(1);
        let revision = editor.session.revision();
        backup.tick(INTERVAL, &editor, &browser);
        // The window shows another document: not modified at its first frame.
        let fresh = Editor::blank(6, 2).unwrap();
        backup.tick(INTERVAL + 0.1, &fresh, &browser);
        assert_eq!(browser.dropped.get(), 1);
        // It is drawn on until it has the very revision the first one was copied at.
        let other = drawn(4);
        assert_eq!(other.session.revision(), revision);
        backup.tick(2.0 * INTERVAL, &other, &browser);
        assert_eq!(browser.stores(), 2, "it is not mistaken for the copied one");
    }

    #[test]
    fn a_copy_the_browser_refuses_late_is_tried_again_without_a_new_edit() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let editor = drawn(1);
        backup.tick(INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 1);
        // The page's store is asynchronous: its refusal came after `tick` returned.
        browser.refuse("no room");
        backup.tick(2.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 2, "refused, so tried again, edit or not");
        // The second try was kept.
        browser.keep();
        backup.tick(3.0 * INTERVAL, &editor, &browser);
        backup.tick(4.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 2, "kept: left alone");
    }

    #[test]
    fn a_copy_refused_again_and_again_is_tried_at_every_check() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let editor = drawn(1);
        backup.tick(INTERVAL, &editor, &browser);
        for (round, now) in [2.0, 3.0, 4.0].into_iter().enumerate() {
            browser.refuse("no room");
            backup.tick(now * INTERVAL, &editor, &browser);
            assert_eq!(browser.stores(), 2 + round, "check {now}");
        }
    }

    #[test]
    fn a_late_refusal_after_a_copy_that_was_kept_is_tried_again_too() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let mut editor = drawn(1);
        backup.tick(INTERVAL, &editor, &browser);
        backup.tick(2.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 1, "kept, and nothing changed");
        draw(&mut editor, 2);
        backup.tick(3.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 2, "the change is copied");
        browser.refuse("no room");
        backup.tick(4.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 3, "that copy was refused: again");
        assert_eq!(
            browser.stored.borrow()[2],
            write_project(&editor.session.committed_snapshot())
        );
    }

    #[test]
    fn a_browser_that_refuses_within_the_call_is_tried_again_at_the_next_check() {
        let browser = Remembering::default();
        browser.refuse("no room");
        let mut backup = OnlineBackup::default();
        let editor = drawn(1);
        backup.tick(INTERVAL, &editor, &browser);
        backup.tick(2.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 2, "refused, so tried again");
        // The second try was kept, which is what makes the problem go.
        browser.keep();
        backup.tick(3.0 * INTERVAL, &editor, &browser);
        backup.tick(4.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 2, "kept: left alone");
    }

    #[test]
    fn a_refused_copy_leaves_a_copy_to_remove_when_the_drawing_has_nothing_to_save() {
        let browser = Remembering::default();
        browser.refuse("no room");
        let mut backup = OnlineBackup::default();
        let editor = drawn(1);
        backup.tick(INTERVAL, &editor, &browser);
        backup.tick(INTERVAL + 0.1, &saved(editor), &browser);
        assert_eq!(
            browser.dropped.get(),
            1,
            "an older copy could still be there"
        );
    }

    #[test]
    fn a_recovered_drawing_is_already_copied_and_changes_after_it_are_copied() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let mut editor = Editor::recovered(drawn(1).session.into_document());
        backup.recovered(&editor);
        backup.tick(INTERVAL, &editor, &browser);
        assert_eq!(
            browser.stores(),
            0,
            "the browser took the copy over as it is"
        );
        assert_eq!(browser.dropped.get(), 0, "and the drawing needs saving");
        draw(&mut editor, 3);
        backup.tick(2.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 1);
    }

    #[test]
    fn a_recovered_drawing_whose_copy_the_browser_could_not_take_is_copied_at_the_next_check() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let editor = Editor::recovered(drawn(1).session.into_document());
        backup.recovered(&editor);
        backup.tick(INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 0, "taken over as it is, as far as known");
        // The page's transaction that takes the earlier copy over failed after the call returned.
        browser.refuse("no room");
        backup.tick(2.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 1, "so the drawing is copied by the rules");
        assert_eq!(
            browser.stored.borrow()[0],
            write_project(&editor.session.committed_snapshot())
        );
        browser.keep();
        backup.tick(3.0 * INTERVAL, &editor, &browser);
        assert_eq!(browser.stores(), 1, "kept: left alone");
    }

    #[test]
    fn a_recovered_drawing_that_is_downloaded_loses_the_copy_it_took() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        let editor = Editor::recovered(drawn(1).session.into_document());
        backup.recovered(&editor);
        backup.tick(1.0, &saved(editor), &browser);
        assert_eq!(browser.dropped.get(), 1);
    }

    #[test]
    fn the_earlier_copies_are_offered_once_as_the_browser_lists_them() {
        let earlier = vec![
            EarlierBackup {
                id: "a".to_owned(),
                saved_at: 1.0,
            },
            EarlierBackup {
                id: "b".to_owned(),
                saved_at: 2.0,
            },
        ];
        let browser = Remembering {
            earlier: earlier.clone(),
            ..Remembering::default()
        };
        let mut backup = OnlineBackup::default();
        assert_eq!(backup.take_offer(&browser), Some(earlier));
        assert_eq!(backup.take_offer(&browser), None, "once");
        assert_eq!(browser.listings.get(), 1, "the browser is not asked twice");
    }

    #[test]
    fn with_no_earlier_copy_there_is_no_offer_now_or_later() {
        let browser = Remembering::default();
        let mut backup = OnlineBackup::default();
        assert_eq!(backup.take_offer(&browser), None);
        assert_eq!(backup.take_offer(&browser), None);
        assert_eq!(browser.listings.get(), 1);
    }
}
