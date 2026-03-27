use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Goal {
    pub goal_key: String,
    pub title: String,
    pub detail: Option<String>,
    pub status: String,
    pub priority: u32,
    pub depends_on_goal_key: Option<String>,
    pub success_fact_key: Option<String>,
    pub metadata_json: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SubGoal {
    pub sub_goal_key: String,
    pub goal_key: String,
    pub owner_agent: String,
    pub title: String,
    pub detail: Option<String>,
    pub status: String,
    pub priority: u32,
    pub depends_on_sub_goal_key: Option<String>,
    pub success_fact_key: Option<String>,
    pub instruction_text: Option<String>,
    pub stuck_guidance_text: Option<String>,
    pub metadata_json: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Agent {
    pub name: String,
    pub tmux_target: String,
    pub biome_pane_id: Option<String>,
    pub workdir: Option<String>,
    pub default_task: String,
    pub status: String,
    pub current_goal_key: Option<String>,
    pub current_sub_goal_key: Option<String>,
    pub last_capture_preview: Option<String>,
    pub last_seen_at: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Fact {
    pub fact_key: String,
    pub value_json: String,
    pub confidence: f64,
    pub source_type: String,
    pub source_ref: Option<String>,
    pub updated_at: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Action {
    pub id: u64,
    pub agent_name: Option<String>,
    pub action_type: String,
    pub payload_json: Option<String>,
    pub status: String,
    pub reason: Option<String>,
    pub result_text: Option<String>,
    pub created_at: String,
    pub completed_at: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct DashboardData {
    pub goals: Vec<Goal>,
    pub sub_goals: Vec<SubGoal>,
    pub agents: Vec<Agent>,
    pub facts: Vec<Fact>,
    pub actions: Vec<Action>,
    pub last_error: Option<String>,
}
