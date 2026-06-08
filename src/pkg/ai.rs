use futures::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::{
    common::error::{AppError, AppResult},
    config::AiConfig,
};

// ── Service ──

#[derive(Debug, Clone)]
pub struct AiService {
    client: Client,
    base_url: String,
    api_key: String,
    model: String,
}

// ── Request types ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolDefinition {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: FunctionDefinition,
}

#[derive(Debug, Clone, Serialize)]
pub struct FunctionDefinition {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: FunctionCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<ToolDefinition>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_choice: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    stream: bool,
}

// ── Response types (non-stream) ──

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatChoiceMessage,
    #[serde(default, rename = "finish_reason")]
    _finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ChatChoiceMessage {
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    tool_calls: Option<Vec<ToolCall>>,
}

// ── SSE stream chunk types ──

#[derive(Debug, Deserialize)]
struct StreamChunk {
    choices: Vec<StreamChoice>,
}

#[derive(Debug, Deserialize)]
struct StreamChoice {
    delta: StreamDelta,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StreamDelta {
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    tool_calls: Option<Vec<StreamToolCall>>,
}

#[derive(Debug, Deserialize)]
struct StreamToolCall {
    #[serde(default)]
    index: usize,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    function: Option<StreamFunctionCall>,
}

#[derive(Debug, Deserialize)]
struct StreamFunctionCall {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    arguments: Option<String>,
}

// ── Public result types ──

#[derive(Debug, Clone)]
pub enum ChatResult {
    Content(String),
    ToolCalls(Vec<ToolCall>),
}

/// 流式事件
#[derive(Debug, Clone)]
pub enum StreamEvent {
    Delta(String),
    ToolCalls(Vec<ToolCall>),
    Done,
}

// ── ChatMessage helpers ──

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: None,
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: None,
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".to_string(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: None,
        }
    }

    pub fn assistant_tool_calls(tool_calls: Vec<ToolCall>) -> Self {
        Self {
            role: "assistant".to_string(),
            content: None,
            tool_calls: Some(tool_calls),
            tool_call_id: None,
        }
    }

    pub fn tool(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: "tool".to_string(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: Some(tool_call_id.into()),
        }
    }
}

// ── ToolDefinition helper ──

impl ToolDefinition {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: serde_json::Value,
    ) -> Self {
        Self {
            tool_type: "function".to_string(),
            function: FunctionDefinition {
                name: name.into(),
                description: description.into(),
                parameters,
            },
        }
    }
}

// ── AiService impl ──

impl AiService {
    pub fn new(config: &AiConfig) -> Self {
        Self {
            client: Client::new(),
            base_url: config.base_url.trim_end_matches('/').to_string(),
            api_key: config.api_key.clone(),
            model: config.model.clone(),
        }
    }

    /// 非流式调用（支持 tool use）
    pub async fn chat(
        &self,
        messages: Vec<ChatMessage>,
        tools: Option<Vec<ToolDefinition>>,
        temperature: Option<f32>,
        max_tokens: Option<u32>,
    ) -> AppResult<ChatResult> {
        let url = format!("{}/chat/completions", self.base_url);

        let body = ChatRequest {
            model: self.model.clone(),
            messages,
            temperature,
            max_tokens,
            tools,
            tool_choice: None,
            stream: false,
        };

        let response = self
            .client
            .post(&url)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|err| AppError::internal(format!("AI 请求失败: {err}")))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response
                .text()
                .await
                .unwrap_or_else(|_| "无法读取响应".to_string());
            return Err(AppError::internal(format!(
                "AI 返回错误 ({status}): {text}"
            )));
        }

        let resp: ChatResponse = response
            .json()
            .await
            .map_err(|err| AppError::internal(format!("AI 响应解析失败: {err}")))?;

        let choice = resp
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| AppError::internal("AI 返回空结果".to_string()))?;

        if let Some(tool_calls) = choice.message.tool_calls {
            if !tool_calls.is_empty() {
                return Ok(ChatResult::ToolCalls(tool_calls));
            }
        }

        Ok(ChatResult::Content(
            choice.message.content.unwrap_or_default(),
        ))
    }

    /// 流式调用，通过 mpsc channel 发送事件
    pub async fn chat_stream(
        &self,
        messages: Vec<ChatMessage>,
        tools: Option<Vec<ToolDefinition>>,
        temperature: Option<f32>,
        max_tokens: Option<u32>,
    ) -> AppResult<mpsc::Receiver<AppResult<StreamEvent>>> {
        let url = format!("{}/chat/completions", self.base_url);

        let body = ChatRequest {
            model: self.model.clone(),
            messages,
            temperature,
            max_tokens,
            tools,
            tool_choice: None,
            stream: true,
        };

        let response = self
            .client
            .post(&url)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|err| AppError::internal(format!("AI 请求失败: {err}")))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response
                .text()
                .await
                .unwrap_or_else(|_| "无法读取响应".to_string());
            return Err(AppError::internal(format!(
                "AI 返回错误 ({status}): {text}"
            )));
        }

        let (tx, rx) = mpsc::channel(64);
        let mut stream = response.bytes_stream();

        tokio::spawn(async move {
            let mut buf = String::new();
            // 累积 tool_call 分片: index -> (id, name, arguments)
            let mut tool_acc: Vec<(String, String, String)> = Vec::new();

            while let Some(chunk_result) = stream.next().await {
                let bytes = match chunk_result {
                    Ok(b) => b,
                    Err(err) => {
                        let _ = tx
                            .send(Err(AppError::internal(format!("流读取失败: {err}"))))
                            .await;
                        return;
                    }
                };

                buf.push_str(&String::from_utf8_lossy(&bytes));

                // SSE 按行解析
                while let Some(pos) = buf.find('\n') {
                    let line = buf[..pos].trim().to_string();
                    buf = buf[pos + 1..].to_string();

                    if line.is_empty() || line.starts_with(':') {
                        continue;
                    }

                    let data = if let Some(d) = line.strip_prefix("data: ") {
                        d.trim()
                    } else {
                        continue;
                    };

                    if data == "[DONE]" {
                        // 如果有累积的 tool_calls，先发送
                        if !tool_acc.is_empty() {
                            let calls = tool_acc
                                .drain(..)
                                .map(|(id, name, args)| ToolCall {
                                    id,
                                    tool_type: "function".to_string(),
                                    function: FunctionCall {
                                        name,
                                        arguments: args,
                                    },
                                })
                                .collect();
                            let _ = tx.send(Ok(StreamEvent::ToolCalls(calls))).await;
                        }
                        let _ = tx.send(Ok(StreamEvent::Done)).await;
                        return;
                    }

                    let chunk: StreamChunk = match serde_json::from_str(data) {
                        Ok(c) => c,
                        Err(_) => continue,
                    };

                    for choice in chunk.choices {
                        // 文本内容
                        if let Some(text) = choice.delta.content {
                            if !text.is_empty() {
                                let _ = tx.send(Ok(StreamEvent::Delta(text))).await;
                            }
                        }
                        // tool_call 分片累积
                        if let Some(tc_deltas) = choice.delta.tool_calls {
                            for tc in tc_deltas {
                                let idx = tc.index;
                                // 扩展 vec
                                while tool_acc.len() <= idx {
                                    tool_acc.push((String::new(), String::new(), String::new()));
                                }
                                if let Some(id) = tc.id {
                                    tool_acc[idx].0 = id;
                                }
                                if let Some(f) = tc.function {
                                    if let Some(name) = f.name {
                                        tool_acc[idx].1 = name;
                                    }
                                    if let Some(args) = f.arguments {
                                        tool_acc[idx].2.push_str(&args);
                                    }
                                }
                            }
                        }
                        // finish_reason == "tool_calls" 时直接发送
                        if choice.finish_reason.as_deref() == Some("tool_calls")
                            && !tool_acc.is_empty()
                        {
                            let calls = tool_acc
                                .drain(..)
                                .map(|(id, name, args)| ToolCall {
                                    id,
                                    tool_type: "function".to_string(),
                                    function: FunctionCall {
                                        name,
                                        arguments: args,
                                    },
                                })
                                .collect();
                            let _ = tx.send(Ok(StreamEvent::ToolCalls(calls))).await;
                        }
                    }
                }
            }

            // 流结束但没收到 [DONE]
            let _ = tx.send(Ok(StreamEvent::Done)).await;
        });

        Ok(rx)
    }
}
