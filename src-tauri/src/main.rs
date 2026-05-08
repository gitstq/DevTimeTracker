#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use chrono::{DateTime, Local, NaiveDateTime, Utc};
use rusqlite::{params, Connection, Result as SqliteResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{Manager, State, SystemTray, SystemTrayEvent, SystemTrayMenu, SystemTrayMenuItem};
use tokio::time::{interval, Duration};
use uuid::Uuid;

// 数据结构定义
#[derive(Debug, Serialize, Deserialize, Clone)]
struct ActivityRecord {
    id: String,
    app_name: String,
    window_title: String,
    start_time: String,
    end_time: Option<String>,
    duration_seconds: i64,
    category: String,
    project_name: Option<String>,
    is_coding: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct DailyStats {
    date: String,
    total_seconds: i64,
    coding_seconds: i64,
    meeting_seconds: i64,
    browsing_seconds: i64,
    other_seconds: i64,
    project_breakdown: HashMap<String, i64>,
    hourly_distribution: Vec<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct ProductivityInsight {
    insight_type: String,
    title: String,
    description: String,
    recommendation: String,
    score: i32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Settings {
    tracking_enabled: bool,
    idle_threshold_minutes: i64,
    work_hours_start: String,
    work_hours_end: String,
    tracked_apps: Vec<String>,
    api_key: Option<String>,
}

// 数据库管理结构体
struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    fn new() -> SqliteResult<Self> {
        let db_path = Self::get_db_path()?;
        let conn = Connection::open(db_path)?;
        
        // 创建表结构
        conn.execute(
            "CREATE TABLE IF NOT EXISTS activities (
                id TEXT PRIMARY KEY,
                app_name TEXT NOT NULL,
                window_title TEXT NOT NULL,
                start_time TEXT NOT NULL,
                end_time TEXT,
                duration_seconds INTEGER DEFAULT 0,
                category TEXT DEFAULT 'other',
                project_name TEXT,
                is_coding BOOLEAN DEFAULT 0
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                path TEXT,
                created_at TEXT NOT NULL
            )",
            [],
        )?;
        
        // 插入默认设置
        let default_settings = vec![
            ("tracking_enabled", "true"),
            ("idle_threshold_minutes", "5"),
            ("work_hours_start", "09:00"),
            ("work_hours_end", "18:00"),
            ("tracked_apps", "[\"code\", \"idea\", \"pycharm\", \"webstorm\", \"vscode\", \"cursor\", \"terminal\", \"iterm\", \"github\", \"git\", \"sublime\", \"atom\", \"vim\", \"neovim\"]"),
        ];
        
        for (key, value) in default_settings {
            conn.execute(
                "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
                params![key, value],
            )?;
        }
        
        Ok(Database {
            conn: Mutex::new(conn),
        })
    }
    
    fn get_db_path() -> SqliteResult<PathBuf> {
        let mut path = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("DevTimeTracker");
        fs::create_dir_all(&path)?;
        path.push("data.db");
        Ok(path)
    }
    
    fn insert_activity(&self, activity: &ActivityRecord) -> SqliteResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO activities (id, app_name, window_title, start_time, end_time, 
             duration_seconds, category, project_name, is_coding) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                activity.id,
                activity.app_name,
                activity.window_title,
                activity.start_time,
                activity.end_time,
                activity.duration_seconds,
                activity.category,
                activity.project_name,
                activity.is_coding
            ],
        )?;
        Ok(())
    }
    
    fn update_activity_end_time(&self, id: &str, end_time: &str, duration: i64) -> SqliteResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE activities SET end_time = ?1, duration_seconds = ?2 WHERE id = ?3",
            params![end_time, duration, id],
        )?;
        Ok(())
    }
    
    fn get_activities_by_date(&self, date: &str) -> SqliteResult<Vec<ActivityRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT * FROM activities WHERE date(start_time) = ?1 ORDER BY start_time DESC"
        )?;
        
        let activities = stmt.query_map(params![date], |row| {
            Ok(ActivityRecord {
                id: row.get(0)?,
                app_name: row.get(1)?,
                window_title: row.get(2)?,
                start_time: row.get(3)?,
                end_time: row.get(4)?,
                duration_seconds: row.get(5)?,
                category: row.get(6)?,
                project_name: row.get(7)?,
                is_coding: row.get(8)?,
            })
        })?;
        
        activities.collect()
    }
    
    fn get_activities_by_range(&self, start: &str, end: &str) -> SqliteResult<Vec<ActivityRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT * FROM activities WHERE date(start_time) >= ?1 AND date(start_time) <= ?2 ORDER BY start_time DESC"
        )?;
        
        let activities = stmt.query_map(params![start, end], |row| {
            Ok(ActivityRecord {
                id: row.get(0)?,
                app_name: row.get(1)?,
                window_title: row.get(2)?,
                start_time: row.get(3)?,
                end_time: row.get(4)?,
                duration_seconds: row.get(5)?,
                category: row.get(6)?,
                project_name: row.get(7)?,
                is_coding: row.get(8)?,
            })
        })?;
        
        activities.collect()
    }
    
    fn get_setting(&self, key: &str) -> SqliteResult<Option<String>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }
    
    fn update_setting(&self, key: &str, value: &str) -> SqliteResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }
}

// 应用状态
struct AppState {
    db: Arc<Database>,
    current_activity: Arc<Mutex<Option<ActivityRecord>>>,
    tracking_enabled: Arc<Mutex<bool>>,
}

// 检测当前活动窗口（模拟实现，实际平台需要不同实现）
fn detect_current_activity() -> Option<(String, String)> {
    // 这里应该使用平台特定的API检测当前窗口
    // 由于跨平台复杂性，这里提供一个模拟实现
    // 实际实现可以使用 active-win-pos-rs 或其他库
    
    // 模拟检测
    Some(("Visual Studio Code".to_string(), "main.rs - DevTimeTracker".to_string()))
}

// 分类应用
fn categorize_app(app_name: &str) -> (&'static str, bool) {
    let app_lower = app_name.to_lowercase();
    
    let coding_apps = ["code", "vscode", "cursor", "idea", "pycharm", "webstorm", 
                       "sublime", "atom", "vim", "neovim", "terminal", "iterm", 
                       "github", "git", "xcode", "android studio"];
    
    let meeting_apps = ["zoom", "teams", "meet", "slack", "discord", "webex"];
    
    let browser_apps = ["chrome", "firefox", "safari", "edge", "opera"];
    
    if coding_apps.iter().any(|&app| app_lower.contains(app)) {
        ("coding", true)
    } else if meeting_apps.iter().any(|&app| app_lower.contains(app)) {
        ("meeting", false)
    } else if browser_apps.iter().any(|&app| app_lower.contains(app)) {
        ("browsing", false)
    } else {
        ("other", false)
    }
}

// 提取项目名称
fn extract_project_name(window_title: &str) -> Option<String> {
    // 从窗口标题提取项目名（简化实现）
    if window_title.contains(" - ") {
        window_title.split(" - ").last().map(|s| s.to_string())
    } else {
        None
    }
}

// Tauri 命令
#[tauri::command]
async fn start_tracking(state: State<'_, AppState>) -> Result<(), String> {
    *state.tracking_enabled.lock().unwrap() = true;
    state.db.update_setting("tracking_enabled", "true").map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn stop_tracking(state: State<'_, AppState>) -> Result<(), String> {
    *state.tracking_enabled.lock().unwrap() = false;
    state.db.update_setting("tracking_enabled", "false").map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_today_stats(state: State<'_, AppState>) -> Result<DailyStats, String> {
    let today = Local::now().format("%Y-%m-%d").to_string();
    let activities = state.db.get_activities_by_date(&today).map_err(|e| e.to_string())?;
    
    let mut stats = DailyStats {
        date: today,
        total_seconds: 0,
        coding_seconds: 0,
        meeting_seconds: 0,
        browsing_seconds: 0,
        other_seconds: 0,
        project_breakdown: HashMap::new(),
        hourly_distribution: vec![0; 24],
    };
    
    for activity in activities {
        stats.total_seconds += activity.duration_seconds;
        
        match activity.category.as_str() {
            "coding" => stats.coding_seconds += activity.duration_seconds,
            "meeting" => stats.meeting_seconds += activity.duration_seconds,
            "browsing" => stats.browsing_seconds += activity.duration_seconds,
            _ => stats.other_seconds += activity.duration_seconds,
        }
        
        if let Some(project) = activity.project_name {
            *stats.project_breakdown.entry(project).or_insert(0) += activity.duration_seconds;
        }
        
        // 计算小时分布
        if let Ok(datetime) = DateTime::parse_from_rfc3339(&activity.start_time) {
            let hour = datetime.hour() as usize;
            if hour < 24 {
                stats.hourly_distribution[hour] += activity.duration_seconds;
            }
        }
    }
    
    Ok(stats)
}

#[tauri::command]
async fn get_weekly_stats(state: State<'_, AppState>) -> Result<Vec<DailyStats>, String> {
    let today = Local::now();
    let week_ago = today - chrono::Duration::days(6);
    
    let start = week_ago.format("%Y-%m-%d").to_string();
    let end = today.format("%Y-%m-%d").to_string();
    
    let activities = state.db.get_activities_by_range(&start, &end).map_err(|e| e.to_string())?;
    
    let mut daily_map: HashMap<String, DailyStats> = HashMap::new();
    
    for i in 0..7 {
        let date = (today - chrono::Duration::days(i)).format("%Y-%m-%d").to_string();
        daily_map.insert(date.clone(), DailyStats {
            date,
            total_seconds: 0,
            coding_seconds: 0,
            meeting_seconds: 0,
            browsing_seconds: 0,
            other_seconds: 0,
            project_breakdown: HashMap::new(),
            hourly_distribution: vec![0; 24],
        });
    }
    
    for activity in activities {
        let date = if let Ok(datetime) = DateTime::parse_from_rfc3339(&activity.start_time) {
            datetime.format("%Y-%m-%d").to_string()
        } else {
            continue;
        };
        
        if let Some(stats) = daily_map.get_mut(&date) {
            stats.total_seconds += activity.duration_seconds;
            
            match activity.category.as_str() {
                "coding" => stats.coding_seconds += activity.duration_seconds,
                "meeting" => stats.meeting_seconds += activity.duration_seconds,
                "browsing" => stats.browsing_seconds += activity.duration_seconds,
                _ => stats.other_seconds += activity.duration_seconds,
            }
        }
    }
    
    let mut result: Vec<DailyStats> = daily_map.into_values().collect();
    result.sort_by(|a, b| b.date.cmp(&a.date));
    
    Ok(result)
}

#[tauri::command]
async fn get_productivity_insights(state: State<'_, AppState>) -> Result<Vec<ProductivityInsight>, String> {
    let today = Local::now().format("%Y-%m-%d").to_string();
    let activities = state.db.get_activities_by_date(&today).map_err(|e| e.to_string())?;
    
    let mut insights = Vec::new();
    
    // 计算总编码时间
    let total_coding: i64 = activities.iter()
        .filter(|a| a.category == "coding")
        .map(|a| a.duration_seconds)
        .sum();
    
    let total_time: i64 = activities.iter()
        .map(|a| a.duration_seconds)
        .sum();
    
    // 洞察1: 编码专注度
    if total_time > 0 {
        let coding_ratio = (total_coding as f64 / total_time as f64 * 100.0) as i32;
        let (title, desc, rec, score) = if coding_ratio > 60 {
            ("🎯 高编码专注度", 
             format!("今日编码时间占比 {}%，表现优秀！", coding_ratio),
             "保持这种状态，考虑适当休息避免疲劳。",
             coding_ratio)
        } else if coding_ratio > 30 {
            ("⚖️ 平衡的工作模式",
             format!("今日编码时间占比 {}%，工作分配较为均衡。", coding_ratio),
             "可以尝试减少会议或浏览器时间，提升编码专注度。",
             coding_ratio)
        } else {
            ("📊 编码时间偏低",
             format!("今日编码时间仅占 {}%，可能被其他事务分散了注意力。", coding_ratio),
             "建议使用番茄工作法，设定专注编码的时间段。",
             coding_ratio)
        };
        
        insights.push(ProductivityInsight {
            insight_type: "focus".to_string(),
            title: title.to_string(),
            description: desc,
            recommendation: rec.to_string(),
            score,
        });
    }
    
    // 洞察2: 工作时间段分析
    let mut morning_seconds = 0i64;
    let mut afternoon_seconds = 0i64;
    let mut evening_seconds = 0i64;
    
    for activity in &activities {
        if let Ok(datetime) = DateTime::parse_from_rfc3339(&activity.start_time) {
            let hour = datetime.hour();
            if hour >= 9 && hour < 12 {
                morning_seconds += activity.duration_seconds;
            } else if hour >= 14 && hour < 18 {
                afternoon_seconds += activity.duration_seconds;
            } else if hour >= 20 && hour < 23 {
                evening_seconds += activity.duration_seconds;
            }
        }
    }
    
    let peak_time = if morning_seconds >= afternoon_seconds && morning_seconds >= evening_seconds {
        "上午"
    } else if afternoon_seconds >= evening_seconds {
        "下午"
    } else {
        "晚上"
    };
    
    insights.push(ProductivityInsight {
        insight_type: "peak_time".to_string(),
        title: "⏰ 高效时段分析".to_string(),
        description: format!("你的高效工作时段是{}，这段时间产出了最多的代码。", peak_time),
        recommendation: "将重要且复杂的编码任务安排在高效时段，提升整体产出。".to_string(),
        score: 75,
    });
    
    // 洞察3: 项目分布
    let mut project_times: HashMap<String, i64> = HashMap::new();
    for activity in &activities {
        if let Some(ref project) = activity.project_name {
            *project_times.entry(project.clone()).or_insert(0) += activity.duration_seconds;
        }
    }
    
    if project_times.len() > 1 {
        insights.push(ProductivityInsight {
            insight_type: "multitasking".to_string(),
            title: "🔄 多项目并行".to_string(),
            description: format!("今日参与了 {} 个不同项目的工作。", project_times.len()),
            recommendation: "频繁切换项目可能影响专注度，建议合理安排时间块。".to_string(),
            score: 60,
        });
    }
    
    Ok(insights)
}

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    let tracking_enabled = state.db.get_setting("tracking_enabled")
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "true".to_string()) == "true";
    
    let idle_threshold = state.db.get_setting("idle_threshold_minutes")
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "5".to_string())
        .parse::<i64>()
        .unwrap_or(5);
    
    let work_start = state.db.get_setting("work_hours_start")
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "09:00".to_string());
    
    let work_end = state.db.get_setting("work_hours_end")
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "18:00".to_string());
    
    let tracked_apps_str = state.db.get_setting("tracked_apps")
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "[]".to_string());
    
    let tracked_apps: Vec<String> = serde_json::from_str(&tracked_apps_str)
        .unwrap_or_else(|_| vec![]);
    
    Ok(Settings {
        tracking_enabled,
        idle_threshold_minutes: idle_threshold,
        work_hours_start: work_start,
        work_hours_end: work_end,
        tracked_apps,
        api_key: None,
    })
}

#[tauri::command]
async fn update_settings(settings: Settings, state: State<'_, AppState>) -> Result<(), String> {
    state.db.update_setting("tracking_enabled", &settings.tracking_enabled.to_string())
        .map_err(|e| e.to_string())?;
    state.db.update_setting("idle_threshold_minutes", &settings.idle_threshold_minutes.to_string())
        .map_err(|e| e.to_string())?;
    state.db.update_setting("work_hours_start", &settings.work_hours_start)
        .map_err(|e| e.to_string())?;
    state.db.update_setting("work_hours_end", &settings.work_hours_end)
        .map_err(|e| e.to_string())?;
    
    let tracked_apps_json = serde_json::to_string(&settings.tracked_apps)
        .map_err(|e| e.to_string())?;
    state.db.update_setting("tracked_apps", &tracked_apps_json)
        .map_err(|e| e.to_string())?;
    
    Ok(())
}

// 后台跟踪任务
async fn tracking_task(state: Arc<AppState>) {
    let mut interval = interval(Duration::from_secs(5));
    let mut last_activity_id: Option<String> = None;
    let mut last_app: Option<String> = None;
    let mut last_title: Option<String> = None;
    let mut activity_start: Option<DateTime<Utc>> = None;
    
    loop {
        interval.tick().await;
        
        let tracking_enabled = *state.tracking_enabled.lock().unwrap();
        if !tracking_enabled {
            continue;
        }
        
        // 检测当前活动
        if let Some((app_name, window_title)) = detect_current_activity() {
            let now = Utc::now();
            
            // 检查是否是新活动
            let is_new_activity = last_app.as_ref() != Some(&app_name) 
                || last_title.as_ref() != Some(&window_title);
            
            if is_new_activity {
                // 结束上一个活动
                if let Some(ref id) = last_activity_id {
                    if let Some(start) = activity_start {
                        let duration = (now - start).num_seconds();
                        let _ = state.db.update_activity_end_time(id, &now.to_rfc3339(), duration);
                    }
                }
                
                // 开始新活动
                let (category, is_coding) = categorize_app(&app_name);
                let project = extract_project_name(&window_title);
                
                let new_activity = ActivityRecord {
                    id: Uuid::new_v4().to_string(),
                    app_name: app_name.clone(),
                    window_title: window_title.clone(),
                    start_time: now.to_rfc3339(),
                    end_time: None,
                    duration_seconds: 0,
                    category: category.to_string(),
                    project_name: project,
                    is_coding,
                };
                
                let _ = state.db.insert_activity(&new_activity);
                
                last_activity_id = Some(new_activity.id);
                last_app = Some(app_name);
                last_title = Some(window_title);
                activity_start = Some(now);
            }
        }
    }
}

fn main() {
    // 初始化数据库
    let db = Arc::new(Database::new().expect("Failed to initialize database"));
    
    let app_state = Arc::new(AppState {
        db: db.clone(),
        current_activity: Arc::new(Mutex::new(None)),
        tracking_enabled: Arc::new(Mutex::new(true)),
    });
    
    // 启动后台跟踪任务
    let tracking_state = app_state.clone();
    tokio::spawn(async move {
        tracking_task(tracking_state).await;
    });
    
    // 创建系统托盘菜单
    let tray_menu = SystemTrayMenu::new()
        .add_item(SystemTrayMenuItem::new("显示", "show"))
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(SystemTrayMenuItem::new("退出", "quit"));
    
    let system_tray = SystemTray::new().with_menu(tray_menu);
    
    tauri::Builder::default()
        .manage(AppState {
            db: db.clone(),
            current_activity: Arc::new(Mutex::new(None)),
            tracking_enabled: Arc::new(Mutex::new(true)),
        })
        .system_tray(system_tray)
        .on_system_tray_event(|app, event| {
            match event {
                SystemTrayEvent::MenuItemClick { id, .. } => {
                    match id.as_str() {
                        "quit" => {
                            std::process::exit(0);
                        }
                        "show" => {
                            if let Some(window) = app.get_window("main") {
                                window.show().unwrap();
                                window.set_focus().unwrap();
                            }
                        }
                        _ => {}
                    }
                }
                SystemTrayEvent::LeftClick { .. } => {
                    if let Some(window) = app.get_window("main") {
                        window.show().unwrap();
                        window.set_focus().unwrap();
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            start_tracking,
            stop_tracking,
            get_today_stats,
            get_weekly_stats,
            get_productivity_insights,
            get_settings,
            update_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
