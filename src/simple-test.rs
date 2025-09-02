use serde::{Deserialize, Serialize};
use simple_enum::SimpleEnum;

// 使用整数类型的code
#[derive(SimpleEnum, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Status {
    #[simple_enum(code = 1, desc = "活跃状态")]
    Active,
    #[simple_enum(code = 0, desc = "非活跃状态")]
    Inactive,
    #[simple_enum(code = 2, desc = "暂停状态")]
    Suspended,
}

// 使用字符串类型的code
#[derive(SimpleEnum, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UserType {
    #[simple_enum(code = "ADMIN", desc = "管理员用户")]
    Admin,
    #[simple_enum(code = "USER", desc = "普通用户")]
    Regular,
    #[simple_enum(code = "GUEST", desc = "访客用户")]
    Guest,
}

// 使用更大的整数类型的code
#[derive(SimpleEnum, Debug, PartialEq)]
pub enum Priority {
    #[simple_enum(code = 100, desc = "高优先级")]
    High,
    #[simple_enum(code = 50, desc = "中优先级")]
    Medium,
    #[simple_enum(code = 10, desc = "低优先级")]
    Low,
}

impl Priority {
    pub fn to_string(&self) -> String {
        match self {
            Priority::High => "HIGH".to_string(),
            Priority::Medium => "MEDIUM".to_string(),
            Priority::Low => "LOW".to_string(),
        }
    }
}

fn main() {
    println!("=== Status 枚举测试 (整数类型code) ===");

    let status = Status::Active;
    println!("to_str(): {}", status.to_str());
    println!("get_code(): {}", status.get_code());
    println!("desc(): {}", status.desc());

    // 测试 from_code (整数)
    let from_code = Status::from_code(1);
    println!("from_code(1): {:?}", from_code);
    assert_eq!(from_code, Some(Status::Active));

    let from_code_inactive = Status::from_code(0);
    println!("from_code(0): {:?}", from_code_inactive);
    assert_eq!(from_code_inactive, Some(Status::Inactive));

    // 测试无效code
    let invalid_code = Status::from_code(999);
    println!("from_code(999): {:?}", invalid_code);
    assert_eq!(invalid_code, None);

    println!("\n=== UserType 枚举测试 (字符串类型code) ===");

    let user_type = UserType::Admin;
    println!("to_str(): {}", user_type.to_str());
    println!("get_code(): {}", user_type.get_code());
    println!("desc(): {}", user_type.desc());

    // 测试 from_code (字符串)
    let from_code_admin = UserType::from_code("ADMIN");
    println!("from_code(\"admin\"): {:?}", from_code_admin);
    assert_eq!(from_code_admin, Some(UserType::Admin));

    let from_code_user = UserType::from_code("USER");
    println!("from_code(\"user\"): {:?}", from_code_user);
    assert_eq!(from_code_user, Some(UserType::Regular));

    // 测试无效code
    let invalid_code = UserType::from_code("invalid");
    println!("from_code(\"invalid\"): {:?}", invalid_code);
    assert_eq!(invalid_code, None);

    println!("\n=== Priority 枚举测试 (大整数类型code) ===");

    let priority = Priority::High;
    println!("to_string(): {}", priority.to_string());
    println!("get_code(): {}", priority.get_code());
    println!("desc(): {}", priority.desc());

    // 测试 from_code (大整数)
    let from_code_high = Priority::from_code(100);
    println!("from_code(100): {:?}", from_code_high);
    assert_eq!(from_code_high, Some(Priority::High));

    let from_code_medium = Priority::from_code(50);
    println!("from_code(50): {:?}", from_code_medium);
    assert_eq!(from_code_medium, Some(Priority::Medium));

    // 测试所有Status变体
    println!("\n=== 所有Status变体 ===");
    let all_statuses = vec![Status::Active, Status::Inactive, Status::Suspended];
    for status in all_statuses {
        println!(
            "{:?} -> str: {}, code: {}, desc: {}",
            status,
            status.to_str(),
            status.get_code(),
            status.desc()
        );
    }

    // 测试所有UserType变体
    println!("\n=== 所有UserType变体 ===");
    let all_user_types = vec![UserType::Admin, UserType::Regular, UserType::Guest];
    for user_type in all_user_types {
        println!(
            "{:?} -> str: {}, code: {}, desc: {}",
            user_type,
            user_type.to_str(),
            user_type.get_code(),
            user_type.desc()
        );
    }

    // 测试所有Priority变体
    println!("\n=== 所有Priority变体 ===");
    let all_priorities = vec![Priority::High, Priority::Medium, Priority::Low];
    for priority in all_priorities {
        println!(
            "{:?} -> str: {}, code: {}, desc: {}",
            priority,
            priority.to_str(),
            priority.get_code(),
            priority.desc()
        );
    }

    println!("\n=== Serde 序列化测试 ===");

    // 测试 serde 序列化
    let status_json = serde_json::to_string(&Status::Active).unwrap();
    println!("Status::Active 序列化为: {}", status_json);

    let user_type_json = serde_json::to_string(&UserType::Admin).unwrap();
    println!("UserType::Admin 序列化为: {}", user_type_json);

    // 测试 serde 反序列化
    let status_from_json: Status = serde_json::from_str("\"ACTIVE\"").unwrap();
    println!("从 \"ACTIVE\" 反序列化得到: {:?}", status_from_json);

    let user_type_from_json: UserType = serde_json::from_str("\"ADMIN\"").unwrap();
    println!("从 \"ADMIN\" 反序列化得到: {:?}", user_type_from_json);

    println!("\n所有测试通过！");
}
