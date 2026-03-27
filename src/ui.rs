use egui::{Color32, RichText, Ui};

use crate::model::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Screen {
    Dashboard,
    Completed,
    Reports,
    GoalDetail(String), // goal_key
    Settings,
}

pub fn status_color(status: &str) -> Color32 {
    match status {
        "completed" => Color32::from_rgb(80, 200, 80),
        "active" => Color32::from_rgb(230, 200, 50),
        "cancelled" => Color32::from_rgb(220, 60, 60),
        "pending" => Color32::from_rgb(160, 160, 160),
        "paused" => Color32::from_rgb(120, 120, 160),
        _ => Color32::from_rgb(180, 180, 180),
    }
}

pub fn render_nav(ui: &mut Ui, current: &Screen) -> Option<Screen> {
    let mut next = None;
    ui.horizontal(|ui| {
        if ui
            .selectable_label(matches!(current, Screen::Dashboard), "Dashboard")
            .clicked()
        {
            next = Some(Screen::Dashboard);
        }
        if ui
            .selectable_label(matches!(current, Screen::Completed), "Completed")
            .clicked()
        {
            next = Some(Screen::Completed);
        }
        if ui
            .selectable_label(matches!(current, Screen::Reports), "Reports")
            .clicked()
        {
            next = Some(Screen::Reports);
        }
        if ui
            .selectable_label(matches!(current, Screen::Settings), "Settings")
            .clicked()
        {
            next = Some(Screen::Settings);
        }
    });
    ui.separator();
    next
}

pub fn render_dashboard(ui: &mut Ui, data: &DashboardData) -> Option<Screen> {
    let mut next = None;

    if let Some(ref err) = data.last_error {
        ui.colored_label(Color32::from_rgb(220, 60, 60), format!("Error: {err}"));
        ui.separator();
    }

    ui.heading("Goals");

    egui::Grid::new("goals_grid")
        .striped(true)
        .min_col_width(60.0)
        .show(ui, |ui| {
            ui.strong("Key");
            ui.strong("Title");
            ui.strong("Status");
            ui.strong("Priority");
            ui.end_row();

            let mut sorted: Vec<_> = data.goals.iter().collect();
            sorted.sort_by(|a, b| a.priority.cmp(&b.priority));

            for goal in &sorted {
                if ui.link(&goal.goal_key).clicked() {
                    next = Some(Screen::GoalDetail(goal.goal_key.clone()));
                }
                ui.label(&goal.title);
                ui.colored_label(status_color(&goal.status), &goal.status);
                ui.label(format!("{}", goal.priority));
                ui.end_row();
            }
        });

    next
}

pub fn render_completed(ui: &mut Ui, data: &DashboardData) -> Option<Screen> {
    let mut next = None;

    ui.heading("Completed Goals");

    let completed: Vec<_> = data.goals.iter().filter(|g| g.status == "completed").collect();

    if completed.is_empty() {
        ui.label("No completed goals.");
        return next;
    }

    egui::Grid::new("completed_grid")
        .striped(true)
        .min_col_width(60.0)
        .show(ui, |ui| {
            ui.strong("Key");
            ui.strong("Title");
            ui.strong("Updated");
            ui.strong("Success Fact");
            ui.end_row();

            for goal in &completed {
                if ui.link(&goal.goal_key).clicked() {
                    next = Some(Screen::GoalDetail(goal.goal_key.clone()));
                }
                ui.label(&goal.title);
                ui.label(&goal.updated_at);

                // Resolve success fact
                if let Some(ref fk) = goal.success_fact_key {
                    if let Some(fact) = data.facts.iter().find(|f| &f.fact_key == fk) {
                        ui.label(truncate(&fact.value_json, 60));
                    } else {
                        ui.label(format!("({fk} not found)"));
                    }
                } else {
                    ui.label("-");
                }
                ui.end_row();
            }
        });

    next
}

pub fn render_reports(ui: &mut Ui, data: &DashboardData) {
    ui.heading("Reports");

    // Status summary
    ui.strong("Goals by Status:");
    let statuses = ["pending", "active", "completed", "cancelled", "paused"];
    for s in statuses {
        let count = data.goals.iter().filter(|g| g.status == s).count();
        if count > 0 {
            ui.horizontal(|ui| {
                ui.colored_label(status_color(s), format!("  {s}: {count}"));
            });
        }
    }

    ui.add_space(8.0);

    // Agents
    let active_agents = data.agents.iter().filter(|a| a.status == "active").count();
    ui.strong(format!("Agents: {} total, {} active", data.agents.len(), active_agents));

    egui::Grid::new("agents_grid")
        .striped(true)
        .min_col_width(60.0)
        .show(ui, |ui| {
            ui.strong("Name");
            ui.strong("Status");
            ui.strong("Goal");
            ui.strong("Last Seen");
            ui.end_row();

            for agent in &data.agents {
                ui.label(&agent.name);
                ui.colored_label(status_color(&agent.status), &agent.status);
                ui.label(agent.current_goal_key.as_deref().unwrap_or("-"));
                ui.label(agent.last_seen_at.as_deref().unwrap_or("-"));
                ui.end_row();
            }
        });

    ui.add_space(8.0);

    // Recent actions
    ui.strong("Recent Actions (last 20):");
    egui::Grid::new("actions_grid")
        .striped(true)
        .min_col_width(40.0)
        .show(ui, |ui| {
            ui.strong("ID");
            ui.strong("Agent");
            ui.strong("Type");
            ui.strong("Status");
            ui.strong("Reason");
            ui.end_row();

            for action in &data.actions {
                ui.label(format!("{}", action.id));
                ui.label(action.agent_name.as_deref().unwrap_or("-"));
                ui.label(&action.action_type);
                ui.colored_label(status_color(&action.status), &action.status);
                ui.label(truncate(action.reason.as_deref().unwrap_or("-"), 40));
                ui.end_row();
            }
        });

    ui.add_space(8.0);

    // Facts
    ui.strong(format!("Facts ({}):", data.facts.len()));
    egui::Grid::new("facts_grid")
        .striped(true)
        .min_col_width(60.0)
        .show(ui, |ui| {
            ui.strong("Key");
            ui.strong("Value");
            ui.strong("Confidence");
            ui.strong("Source");
            ui.end_row();

            for fact in &data.facts {
                ui.label(&fact.fact_key);
                ui.label(truncate(&fact.value_json, 50));
                ui.label(format!("{:.1}", fact.confidence));
                ui.label(&fact.source_type);
                ui.end_row();
            }
        });
}

pub fn render_goal_detail(ui: &mut Ui, goal_key: &str, data: &DashboardData) -> Option<Screen> {
    let mut next = None;

    if ui.button("<< Back to Dashboard").clicked() {
        return Some(Screen::Dashboard);
    }

    let goal = data.goals.iter().find(|g| g.goal_key == goal_key);

    let Some(goal) = goal else {
        ui.colored_label(Color32::from_rgb(220, 60, 60), format!("Goal '{goal_key}' not found"));
        return next;
    };

    ui.heading(format!("{}: {}", goal.goal_key, goal.title));
    ui.horizontal(|ui| {
        ui.label("Status:");
        ui.colored_label(
            status_color(&goal.status),
            RichText::new(&goal.status).strong(),
        );
        ui.label(format!("  Priority: {}", goal.priority));
    });

    if let Some(ref detail) = goal.detail {
        ui.add_space(4.0);
        ui.label(RichText::new("Detail:").strong());
        ui.label(detail);
    }

    if let Some(ref dep) = goal.depends_on_goal_key {
        ui.horizontal(|ui| {
            ui.label("Depends on:");
            if ui.link(dep).clicked() {
                next = Some(Screen::GoalDetail(dep.clone()));
            }
        });
    }

    // Success fact
    if let Some(ref fk) = goal.success_fact_key {
        ui.add_space(4.0);
        ui.label(RichText::new(format!("Success Fact: {fk}")).strong());
        if let Some(fact) = data.facts.iter().find(|f| &f.fact_key == fk) {
            ui.label(format!(
                "  Value: {}  (confidence: {:.1}, source: {})",
                fact.value_json, fact.confidence, fact.source_type
            ));
        } else {
            ui.colored_label(Color32::from_rgb(180, 180, 60), "  (not yet set)");
        }
    }

    ui.add_space(8.0);
    ui.label(format!("Created: {}  |  Updated: {}", goal.created_at, goal.updated_at));

    // Sub-goals
    let subs: Vec<_> = data
        .sub_goals
        .iter()
        .filter(|sg| sg.goal_key == goal_key)
        .collect();

    ui.add_space(12.0);
    ui.heading(format!("Sub-Goals ({})", subs.len()));

    if subs.is_empty() {
        ui.label("No sub-goals.");
    } else {
        egui::Grid::new("subgoals_detail_grid")
            .striped(true)
            .min_col_width(50.0)
            .show(ui, |ui| {
                ui.strong("Key");
                ui.strong("Owner");
                ui.strong("Title");
                ui.strong("Status");
                ui.strong("Priority");
                ui.end_row();

                for sg in &subs {
                    ui.label(&sg.sub_goal_key);
                    ui.label(&sg.owner_agent);
                    ui.label(&sg.title);
                    ui.colored_label(status_color(&sg.status), &sg.status);
                    ui.label(format!("{}", sg.priority));
                    ui.end_row();
                }
            });
    }

    next
}

pub fn render_settings(
    ui: &mut Ui,
    server_url: &mut String,
    database: &mut String,
    auto_refresh: &mut bool,
) {
    ui.heading("Settings");

    ui.horizontal(|ui| {
        ui.label("Server URL:");
        ui.text_edit_singleline(server_url);
    });

    ui.horizontal(|ui| {
        ui.label("Database:");
        ui.text_edit_singleline(database);
    });

    ui.checkbox(auto_refresh, "Auto-refresh (5s)");
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}...", &s[..max])
    }
}
