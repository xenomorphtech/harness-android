use crate::model::*;
use serde_json::Value;

pub struct SpacetimeClient {
    server: String,
    database: String,
    client: reqwest::blocking::Client,
}

impl SpacetimeClient {
    pub fn new(server: &str, database: &str) -> Self {
        Self {
            server: server.trim_end_matches('/').to_string(),
            database: database.to_string(),
            client: reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .unwrap_or_default(),
        }
    }

    fn sql_query(&self, query: &str) -> Result<Vec<Vec<Value>>, String> {
        let url = format!("{}/v1/database/{}/sql", self.server, self.database);
        let resp = self
            .client
            .post(&url)
            .header("Content-Type", "text/plain")
            .body(query.to_string())
            .send()
            .map_err(|e| format!("HTTP error: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("SQL query failed: HTTP {}", resp.status()));
        }

        let parsed: Value = resp.json().map_err(|e| format!("JSON parse error: {e}"))?;
        let rows = parsed
            .as_array()
            .and_then(|arr| arr.first())
            .and_then(|table| table.get("rows"))
            .and_then(|r| r.as_array())
            .cloned()
            .unwrap_or_default();

        Ok(rows
            .into_iter()
            .filter_map(|r| r.as_array().cloned())
            .collect())
    }

    pub fn fetch_all(&self) -> DashboardData {
        let mut data = DashboardData::default();

        match self.fetch_goals() {
            Ok(g) => data.goals = g,
            Err(e) => {
                data.last_error = Some(e);
                return data;
            }
        }
        match self.fetch_sub_goals() {
            Ok(s) => data.sub_goals = s,
            Err(e) => data.last_error = Some(e),
        }
        match self.fetch_agents() {
            Ok(a) => data.agents = a,
            Err(e) => data.last_error = Some(e),
        }
        match self.fetch_facts() {
            Ok(f) => data.facts = f,
            Err(e) => data.last_error = Some(e),
        }
        match self.fetch_actions() {
            Ok(a) => data.actions = a,
            Err(e) => data.last_error = Some(e),
        }

        data
    }

    fn fetch_goals(&self) -> Result<Vec<Goal>, String> {
        let rows = self.sql_query(
            "SELECT goal_key, title, detail, status, priority, depends_on_goal_key, success_fact_key, metadata_json, created_at, updated_at FROM goals",
        )?;
        Ok(rows
            .iter()
            .map(|r| Goal {
                goal_key: str_col(r, 0),
                title: str_col(r, 1),
                detail: opt_col(r, 2),
                status: str_col(r, 3),
                priority: r.get(4).and_then(|v| v.as_u64()).unwrap_or(50) as u32,
                depends_on_goal_key: opt_col(r, 5),
                success_fact_key: opt_col(r, 6),
                metadata_json: opt_col(r, 7),
                created_at: timestamp_col(r, 8),
                updated_at: timestamp_col(r, 9),
            })
            .collect())
    }

    fn fetch_sub_goals(&self) -> Result<Vec<SubGoal>, String> {
        let rows = self.sql_query(
            "SELECT sub_goal_key, goal_key, owner_agent, title, detail, status, priority, depends_on_sub_goal_key, success_fact_key, instruction_text, stuck_guidance_text, metadata_json, created_at, updated_at FROM sub_goals",
        )?;
        Ok(rows
            .iter()
            .map(|r| SubGoal {
                sub_goal_key: str_col(r, 0),
                goal_key: str_col(r, 1),
                owner_agent: str_col(r, 2),
                title: str_col(r, 3),
                detail: opt_col(r, 4),
                status: str_col(r, 5),
                priority: r.get(6).and_then(|v| v.as_u64()).unwrap_or(50) as u32,
                depends_on_sub_goal_key: opt_col(r, 7),
                success_fact_key: opt_col(r, 8),
                instruction_text: opt_col(r, 9),
                stuck_guidance_text: opt_col(r, 10),
                metadata_json: opt_col(r, 11),
                created_at: timestamp_col(r, 12),
                updated_at: timestamp_col(r, 13),
            })
            .collect())
    }

    fn fetch_agents(&self) -> Result<Vec<Agent>, String> {
        let rows = self.sql_query(
            "SELECT name, tmux_target, biome_pane_id, workdir, default_task, status, current_goal_key, current_sub_goal_key, last_capture_preview, last_seen_at, created_at FROM agents",
        )?;
        Ok(rows
            .iter()
            .map(|r| Agent {
                name: str_col(r, 0),
                tmux_target: str_col(r, 1),
                biome_pane_id: opt_col(r, 2),
                workdir: opt_col(r, 3),
                default_task: str_col(r, 4),
                status: str_col(r, 5),
                current_goal_key: opt_col(r, 6),
                current_sub_goal_key: opt_col(r, 7),
                last_capture_preview: opt_col(r, 8),
                last_seen_at: opt_timestamp_col(r, 9),
                created_at: timestamp_col(r, 10),
            })
            .collect())
    }

    fn fetch_facts(&self) -> Result<Vec<Fact>, String> {
        let rows = self.sql_query(
            "SELECT fact_key, value_json, confidence, source_type, source_ref, updated_at FROM facts",
        )?;
        Ok(rows
            .iter()
            .map(|r| Fact {
                fact_key: str_col(r, 0),
                value_json: str_col(r, 1),
                confidence: r.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0),
                source_type: str_col(r, 3),
                source_ref: opt_col(r, 4),
                updated_at: timestamp_col(r, 5),
            })
            .collect())
    }

    fn fetch_actions(&self) -> Result<Vec<Action>, String> {
        let rows = self.sql_query(
            "SELECT id, agent_name, action_type, payload_json, status, reason, result_text, created_at, completed_at FROM actions ORDER BY id DESC LIMIT 20",
        )?;
        Ok(rows
            .iter()
            .map(|r| Action {
                id: r.get(0).and_then(|v| v.as_u64()).unwrap_or(0),
                agent_name: opt_col(r, 1),
                action_type: str_col(r, 2),
                payload_json: opt_col(r, 3),
                status: str_col(r, 4),
                reason: opt_col(r, 5),
                result_text: opt_col(r, 6),
                created_at: timestamp_col(r, 7),
                completed_at: opt_timestamp_col(r, 8),
            })
            .collect())
    }
}

/// Extract a plain string column
fn str_col(row: &[Value], idx: usize) -> String {
    row.get(idx)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

/// Extract a SpacetimeDB Option column: [0, "value"] → Some, [1, []] → None
fn opt_col(row: &[Value], idx: usize) -> Option<String> {
    let val = row.get(idx)?;
    // If it's a direct string, return it
    if let Some(s) = val.as_str() {
        return if s.is_empty() { None } else { Some(s.to_string()) };
    }
    // SpacetimeDB option encoding: [0, value] = Some, [1, []] = None
    let arr = val.as_array()?;
    if arr.first()?.as_u64()? == 0 {
        let inner = arr.get(1)?;
        if let Some(s) = inner.as_str() {
            Some(s.to_string())
        } else {
            Some(inner.to_string())
        }
    } else {
        None
    }
}

/// Extract a timestamp column — SpacetimeDB returns microseconds as a number
fn timestamp_col(row: &[Value], idx: usize) -> String {
    let val = match row.get(idx) {
        Some(v) => v,
        None => return String::new(),
    };
    format_timestamp(val)
}

fn opt_timestamp_col(row: &[Value], idx: usize) -> Option<String> {
    let val = row.get(idx)?;
    // Handle option encoding
    if let Some(arr) = val.as_array() {
        if arr.first()?.as_u64()? == 0 {
            return Some(format_timestamp(arr.get(1)?));
        } else {
            return None;
        }
    }
    Some(format_timestamp(val))
}

fn format_timestamp(val: &Value) -> String {
    if let Some(n) = val.as_u64() {
        // Microseconds since epoch
        let secs = n / 1_000_000;
        let mins = secs / 60;
        let hours = mins / 60;
        let days = hours / 24;
        if days > 365 * 30 {
            // Likely already in a reasonable format, just show as-is
            return val.to_string();
        }
        // Simple relative or absolute display
        format!("{}d {}h {}m ago", days, hours % 24, mins % 60)
    } else if let Some(s) = val.as_str() {
        s.to_string()
    } else {
        val.to_string()
    }
}
