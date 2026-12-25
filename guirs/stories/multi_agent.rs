//! Multi-agent launcher: each agent runs a task in its own window.
//!
//! Agents report progress from a background thread through a channel, waking the
//! application when a message arrives. The coordinator lists every agent and can open
//! its window again after the user closes it.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use guirs::{App, AppControl, IconName, Options, Tone, Ui, Waker, Window};

/// Messages an agent's background task sends to its window.
#[derive(Debug, Clone)]
enum AgentMessage {
    Status { status: String, progress: f32 },
    Done { result: String },
}

/// An agent that can show its state in a window of its own.
struct Agent {
    id: u32,
    name: String,
    status: String,
    progress: f32,
    history: Vec<String>,
    sender: Sender<AgentMessage>,
    receiver: Receiver<AgentMessage>,
    waker: Waker,
    running: bool,
    /// Whether its window has been seen open, so a closed one can be noticed.
    seen: bool,
}

impl Agent {
    fn new(id: u32, name: String) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            id,
            name,
            status: "Idle".into(),
            progress: 0.0,
            history: Vec::new(),
            sender,
            receiver,
            waker: Waker::new(|| {}),
            running: false,
            seen: false,
        }
    }

    fn window(&self) -> Window {
        Window::named(("agent", self.id))
    }

    /// Starts a background task that reports progress to this agent.
    fn start_task(&mut self) {
        if self.running {
            return;
        }
        self.running = true;
        self.status = "Starting".into();
        self.progress = 0.0;

        let task_id = self.history.len() + 1;
        let sender = self.sender.clone();
        let waker = self.waker.clone();
        thread::spawn(move || {
            for i in 1..=10 {
                thread::sleep(Duration::from_millis(300));
                let _ = sender.send(AgentMessage::Status {
                    status: format!("Working {i}/10"),
                    progress: i as f32 / 10.0,
                });
                waker.wake();
            }
            let _ = sender.send(AgentMessage::Done {
                result: format!("Task #{task_id} completed"),
            });
            waker.wake();
        });
    }

    /// Applies messages the background task has sent.
    fn receive(&mut self) {
        while let Ok(message) = self.receiver.try_recv() {
            match message {
                AgentMessage::Status { status, progress } => {
                    self.status = status;
                    self.progress = progress;
                }
                AgentMessage::Done { result } => {
                    self.status = "Idle".into();
                    self.progress = 1.0;
                    self.history.push(result);
                    self.running = false;
                }
            }
        }
    }

    fn show(&mut self, ui: &mut Ui<'_>) {
        ui.set_title(&self.name);
        ui.column().fill().p(16).gap(12).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.heading(&self.name);
                ui.spacer();
                if self.running {
                    ui.badge("Running").tone(Tone::Success);
                } else {
                    ui.badge("Idle").tone(Tone::Neutral);
                }
            });

            if self.running {
                ui.progress(self.progress as f64).w_fill();
            }
            ui.text(&self.status).muted();

            if !self.history.is_empty() {
                ui.separator();
                ui.text("History").muted();
                for task in self.history.iter().rev().take(5) {
                    ui.text(task).truncate();
                }
            }

            ui.separator();
            ui.row().w_fill().gap(8).children(|ui| {
                if ui.button("Start Task").icon(IconName::Play).primary().clicked() {
                    self.start_task();
                }
                if ui.button("Clear").icon(IconName::Trash).ghost().clicked() {
                    self.history.clear();
                }
                ui.spacer();
                if ui.button("Close").icon(IconName::Close).ghost().danger().clicked() {
                    ui.close_window();
                }
            });
        });
    }
}

/// The main window: adds agents, starts them all, and lists their state.
struct Launcher {
    agents: Vec<Agent>,
    next_agent_id: u32,
}

impl Launcher {
    fn new() -> Self {
        Self {
            agents: Vec::new(),
            next_agent_id: 1,
        }
    }

    fn main(&mut self, ui: &mut Ui<'_>) {
        ui.column().fill().p(20).gap(12).children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.title("Multi-Agent Launcher");
                ui.spacer();
                ui.text(format!("{} agents", self.agents.len())).muted();
            });

            ui.row().w_fill().gap(8).children(|ui| {
                if ui.button("Add Agent").icon(IconName::Plus).primary().clicked() {
                    let id = self.next_agent_id;
                    self.next_agent_id += 1;
                    let name = format!("Agent {id}");
                    let options = Options::new(&name).size(400, 350);
                    let agent = Agent::new(id, name);
                    ui.open_window(agent.window(), options);
                    self.agents.push(agent);
                }
                if ui.button("Start All").icon(IconName::Play).ghost().clicked() {
                    for agent in &mut self.agents {
                        agent.start_task();
                    }
                }
                if ui.button("Stop All").icon(IconName::Stop).ghost().danger().clicked() {
                    for agent in &mut self.agents {
                        agent.running = false;
                        agent.status = "Stopped".into();
                    }
                }
            });

            if self.agents.is_empty() {
                ui.text("No agents yet. Add one to open its window.").muted();
            } else {
                ui.separator();
                for agent in &mut self.agents {
                    let open = ui.is_window_open(agent.window());
                    ui.key(agent.id, |ui| {
                        ui.card().p(12).gap(8).children(|ui| {
                            ui.row().w_fill().gap(8).children(|ui| {
                                ui.heading(&agent.name);
                                ui.spacer();
                                if agent.running {
                                    ui.badge("Running").tone(Tone::Success);
                                } else {
                                    ui.badge("Idle").tone(Tone::Neutral);
                                }
                            });
                            ui.row().w_fill().gap(8).children(|ui| {
                                if agent.running {
                                    ui.progress(agent.progress as f64).w_fill();
                                }
                                ui.text(&agent.status).muted().truncate();
                            });
                            ui.row().w_fill().gap(8).children(|ui| {
                                if ui.button("Task").icon(IconName::Play).small().ghost().clicked()
                                {
                                    agent.start_task();
                                }
                                if !open
                                    && ui
                                        .button("Show")
                                        .icon(IconName::Edit)
                                        .small()
                                        .ghost()
                                        .clicked()
                                {
                                    let options = Options::new(&agent.name).size(400, 350);
                                    ui.open_window(agent.window(), options);
                                }
                            });
                        });
                    });
                }
            }
        });
    }
}

impl App for Launcher {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let window = ui.window();
        if let Some(agent) = self.agents.iter_mut().find(|agent| agent.window() == window) {
            return agent.show(ui);
        }
        self.main(ui);
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        let open = app.windows();
        for agent in &mut self.agents {
            agent.waker = app.waker();
            if open.contains(&agent.window()) {
                agent.seen = true;
            }
            agent.receive();
        }
        self.agents.retain(|agent| !agent.seen || open.contains(&agent.window()));
    }
}

fn main() -> Result<(), guirs::Error> {
    let options = Options::new("Multi-Agent Launcher").size(600, 500);
    guirs::run(options, Launcher::new())
}
