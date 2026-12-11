use rmcp::{
    handler::server::wrapper::Parameters,
    tool,
    tool_router,
    model::CallToolResult,
    ErrorData as McpError,
};
use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use crate::models::{RustTopic, CURRICULUM};

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct LessonArgs {
    pub topic: RustTopic,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct UnitArgs {
    pub _dummy: Option<String>,
}

#[derive(Clone)]
pub struct LearningTools;

#[tool_router(server_handler)]
impl LearningTools {
    #[tool(description = "Get a detailed overview of a specific Rust concept.")]
    pub async fn get_lesson_details(&self, Parameters(_args): Parameters<LessonArgs>) -> Result<CallToolResult, McpError> {
        let lesson = CURRICULUM.iter().find(|l| l.topic == _args.topic)
            .unwrap_or_else(|| &CURRICULUM[0]);
            
        Ok(CallToolResult::success(vec![
            rmcp::model::ContentBlock::text(serde_json::to_string(&lesson).unwrap_or_default())
        ]))
    }

    #[tool(description = "Get the full curriculum roadmap for the Rust course.")]
    pub async fn get_curriculum_roadmap(&self, _args: Parameters<UnitArgs>) -> Result<CallToolResult, McpError> {
        Ok(CallToolResult::success(vec![
            rmcp::model::ContentBlock::text(serde_json::to_string(&*CURRICULUM).unwrap_or_default())
        ]))
    }

    #[tool(description = "Generate a personalized learning path based on the user's current mastery level.")]
    pub async fn get_learning_path(&self, Parameters(_args): Parameters<LessonArgs>) -> Result<CallToolResult, McpError> {
        let lesson = CURRICULUM.iter().find(|l| l.topic == _args.topic)
            .unwrap_or_else(|| &CURRICULUM[0]);

        let path = serde_json::json!({
            "current_focus": lesson.topic,
            "prerequisites": if lesson.topic == RustTopic::Borrowing { vec!["Ownership"] } else { vec![] },
            "next_steps": vec!["Advanced Traits", "Generic Programming"],
            "study_plan": format!("Complete the practice problem: {}", lesson.practice_problem)
        });
        
        Ok(CallToolResult::success(vec![
            rmcp::model::ContentBlock::text(path.to_string())
        ]))
    }
}
