// Copyright (C) 2025 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

use pin_project::pin_project;
use std::collections::VecDeque;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio_stream::Stream;

use crate::differ::Differ;
use crate::engine::EData;
use crate::engine::EItem;
use crate::engine::Engine;
use crate::output::ClearLine;
use crate::output::MoveCursorUp;
use crate::output::OutputCommand;
use crate::output::WriteAll;
use crate::process_wrapper::Cmd;
use crate::progbar::progbar_running;
use crate::progbar::progbar_sleeping;
use crate::progbar::spinner_get;
use crate::sys::SysApi;
use crate::time_wrapper::Duration;
use crate::time_wrapper::Instant;

#[derive(Debug, Clone, Copy)]
pub enum State {
    Running,
    Sleeping {
        /// Approximate time when we'll wake up with the next StartRun,
        /// used for the countdown.
        deadline: Instant,
    },
}

#[pin_project(project = ViewProjection)]
pub struct View<SI: SysApi> {
    // Configuration parameters:
    cmd: Cmd,
    refresh: Duration,
    sleep: Duration,
    /// The engine that streams the all events.
    engine: Engine<SI>,
    /// Some engine events generate more than one item; store them
    /// here and yield them in the next calls.
    pending: VecDeque<OutputCommand>,
    /// The differ that stores the lines so that we can compare runs.
    differ: Differ,
    /// Spinner state
    spinner: char,
    start: Instant, // can be start of running or sleep
    duration: Option<Duration>,
    /// If the status is currently visible and has to be cleared.
    printed_status: bool,
    /// Total number of runs.
    total_runs: u32,
    /// Current number of unchanged runs.
    unchanged_runs: u32,
    /// Current state
    state: State,
}

impl<SI: SysApi> View<SI> {
    pub fn new(cmd: Cmd, refresh: Duration, sleep: Duration, engine: Engine<SI>) -> Self {
        View {
            cmd,
            refresh,
            sleep,
            engine,
            pending: VecDeque::default(),
            differ: Differ::default(),
            spinner: '-',
            start: Instant::default(),
            duration: None,
            printed_status: false,
            total_runs: 0,
            unchanged_runs: 0,
            state: State::Sleeping {
                deadline: Default::default(),
            },
        }
    }
}

impl<SI: SysApi> ViewProjection<'_, SI> {
    fn write_line(&mut self, mut s: String) {
        s.push('\n');
        self.pending
            .push_back(OutputCommand::WriteAll(WriteAll(s.as_bytes().to_vec())))
    }

    fn status_maybe_clear(&mut self) {
        if *self.printed_status {
            self.pending
                .push_back(OutputCommand::MoveCursorUp(MoveCursorUp(1)));
            self.pending
                .push_back(OutputCommand::ClearLine(ClearLine {}));
        }
    }

    fn println(&mut self, s: String) {
        self.status_maybe_clear();
        self.write_line(s);
        *self.printed_status = false;
    }

    fn process_line(&mut self, now: Instant, line: String) {
        self.process_line_displayed(now, line, None);
    }

    /// Pushes `line` into the differ, comparing it with previous runs,
    /// and prints the changed lines. `display`, when given, is printed
    /// instead of `line` for the line being pushed, so that the stored
    /// version can stay stable across runs.
    fn process_line_displayed(&mut self, now: Instant, line: String, display: Option<String>) {
        let was_changed = self.differ.has_changed();
        self.differ.push(line);
        let mut differ = std::mem::take(self.differ);
        if differ.has_changed() {
            if !was_changed && *self.total_runs > 0 {
                self.println(ofmt!(&now, "change detected"));
            }
            let mut lines = (&mut differ).peekable();
            while let Some(line) = lines.next() {
                if lines.peek().is_none() {
                    self.println(display.clone().unwrap_or(line));
                } else {
                    self.println(line);
                }
            }
        }
        *self.differ = differ;
    }

    fn status_update_running(&mut self, now: Instant) {
        self.status_maybe_clear();
        let mut spinner = *self.spinner;
        self.write_line(ofmt!(
            &now,
            "{}",
            progbar_running(
                150,                       // width: usize,
                *self.unchanged_runs,      // runs: u32,
                &now,                      // now: &Instant,
                self.start,                // start: &Instant,
                *self.duration,            // duration: Option<&Duration>,
                self.refresh,              // refresh: &Duration,
                spinner_get(&mut spinner)  // spinner: char,
            )
            .unwrap()
        ));
        *self.spinner = spinner;
        *self.printed_status = true;
    }

    fn status_update_sleeping(&mut self, now: Instant, deadline: Instant) {
        self.status_maybe_clear();
        let mut spinner = *self.spinner;
        // Use self.start (when sleep began) instead of now:
        self.write_line(ofmt!(
            self.start,
            "{}",
            progbar_sleeping(
                *self.unchanged_runs,
                self.sleep,
                &now,
                &deadline,
                spinner_get(&mut spinner)
            )
        ));
        *self.spinner = spinner;
        *self.printed_status = true;
    }
}

impl<SI: SysApi> Stream for View<SI> {
    type Item = OutputCommand;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let mut this = self.as_mut().project();
        if let Some(output) = this.pending.pop_front() {
            return Poll::Ready(Some(output));
        }
        let item = Pin::new(&mut this.engine).poll_next(cx);
        match this.state {
            State::Running => {
                match item {
                    Poll::Pending => Poll::Pending,
                    Poll::Ready(None) => Poll::Ready(None),
                    Poll::Ready(Some(EItem { time: now, data })) => match data {
                        EData::StartSleep(deadline) => {
                            *this.state = State::Sleeping { deadline };
                            self.poll_next(cx)
                        }
                        EData::LineOut(line) => {
                            this.process_line(now, line);
                            this.status_update_running(now);
                            self.poll_next(cx)
                        }
                        EData::LineErr(line) => {
                            this.process_line(now, line);
                            this.status_update_running(now);
                            self.poll_next(cx)
                        }
                        EData::Msg(msg) => {
                            this.println(ofmt!(&now, "{}", msg));
                            this.status_update_running(now);
                            self.poll_next(cx)
                        }
                        EData::Done(sts) => {
                            // This line closes the run for the differ: it is what
                            // makes a run with fewer trailing lines than the
                            // previous one look changed.
                            let line = ofmt_timeless!("subprocess exited with {}", sts);
                            let display = ofmt!(&now, "subprocess exited with {}", sts);
                            this.process_line_displayed(now, line, Some(display));
                            *this.duration = Some(&now - this.start);
                            // Sleeping starts now
                            *this.start = now;
                            *this.total_runs += 1;
                            if !this.differ.has_changed() {
                                *this.unchanged_runs += 1;
                            } else {
                                *this.unchanged_runs = 0;
                            }
                            self.poll_next(cx)
                        }
                        EData::Err(e) => {
                            this.println(ofmt!(&now, "err {:?}", e));
                            self.poll_next(cx)
                        }
                        EData::Tick => {
                            this.status_update_running(now);
                            self.poll_next(cx)
                        }
                        _ => {
                            panic!("unexpected data while running: {:?}", data);
                        }
                    },
                }
            }
            State::Sleeping { deadline } => match item {
                Poll::Pending => Poll::Pending,
                Poll::Ready(None) => Poll::Ready(None),
                Poll::Ready(Some(EItem { time: now, data })) => match data {
                    EData::StartRun => {
                        if *this.total_runs == 0 {
                            this.println(ofmt!(&now, "start execution"));
                        }
                        this.differ.reset();
                        *this.start = now;
                        this.status_update_running(now);
                        this.process_line(now, ofmt_timeless!("+ {}", this.cmd));
                        *this.state = State::Running;
                        self.poll_next(cx)
                    }
                    EData::Msg(msg) => {
                        this.println(ofmt!(&now, "{}", msg));
                        self.poll_next(cx)
                    }
                    EData::Err(e) => {
                        this.println(ofmt!(&now, "err {:?}", e));
                        self.poll_next(cx)
                    }
                    EData::Tick => {
                        let deadline = *deadline;
                        this.status_update_sleeping(now, deadline);
                        self.poll_next(cx)
                    }
                    _ => {
                        panic!("unexpected data while sleeping: {:?}", data);
                    }
                },
            },
        }
    }
}
