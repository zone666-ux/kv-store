use std::collections::HashMap;
use std::path::PathBuf;

/// 核心存储结构体
#[allow(dead_code)]
pub struct KvStore {
    map: HashMap<String, String>,
    path: PathBuf,
}

impl KvStore {
    /// 1. 初始化一个新的KvStore实例
    pub fn new(path: PathBuf) -> Self {
        KvStore {
            map: HashMap::new(),
            path,
        }
    }

    ///2. 插入或者更新一个键值对
    /// 注意： 这里需要修改内部的map，所有使用了&mut self
    pub fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }

    ///3.根据键获取对应的值
    /// 注意：我们只需要读取数据，所以使用&self。
    /// 返回值是Option<&String>, 因为键可能不存在（None），也可能存在（something）
    pub fn get(&self, key: String) -> Option<&String> {
        self.map.get(&key)
    }

    ///4.根据键删除对应的键值对
    pub fn remove(&mut self, key: String) -> Option<String> {
        self.map.remove(&key)
    }
}

fn main() {
    // 临时在main函数里测试一下我们的内存存储
    let mut store = KvStore::new(PathBuf::from("kv.db"));

    // 测试set
    store.set("course".to_string(), "Rust-Camp".to_string());

    // 测试get并使用match模式匹配优雅地处理结果
    match store.get("course".to_string()) {
        Some(value) => println!("找到了!course = {}", value),
        None => println!("键不存在!"),
    }
}
