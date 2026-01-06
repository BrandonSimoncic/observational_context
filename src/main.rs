use anyhow::Result;
use rclrs::*;
use std_msgs::msg::String;
use std::sync::{Arc, Mutex};
mod lib;

struct STMNode {
    _node: rclrs::Node,
    _subscription: rclrs::Subscription<String>,
    short_term_memory: Arc<Mutex<lib::ShortTermMem>>,
    feature_publisher: Arc<rclrs::Publisher<String>>,
}

impl STMNode {
    fn new(executor: &Executor) -> Result<Self, RclrsError> {
        let node = executor.create_node("memory_rs_node")?;
        
        // Create publisher for condensed features
        let feature_publisher = Arc::new(node.create_publisher::<String>("/short_term_memory")?);
        
        let short_term_memory = Arc::new(Mutex::new(lib::ShortTermMem::new()));
        let short_term_memory_clone = Arc::clone(&short_term_memory);
        let feature_publisher_clone = Arc::clone(&feature_publisher);
        
        // Create subscriber for captions
        let caption_subscription = node.create_subscription::<String, _>(
            "caption_system",
            move |msg: String| {
                Self::memory_callback(msg, Arc::clone(&short_term_memory_clone), Arc::clone(&feature_publisher_clone));
            },
        )?;
        
        Ok(STMNode {
            _node: node,
            _subscription: caption_subscription,
            short_term_memory,
            feature_publisher,
        })
    }
    
    fn memory_callback(msg: String, memory: Arc<Mutex<lib::ShortTermMem>>, publisher: Arc<rclrs::Publisher<String>>) {
        println!("Received caption: {}", msg.data);
        
        // Add caption to short-term memory
        if let Ok(mut mem) = memory.lock() {
            mem.add(msg.data.clone());
            
            // Get condensed feature and publish it
            let condensed_feature = mem.get_condensed_feature();
            let count = mem.get_count();
            
            println!("Short-term memory now contains {} entries", count);
            
            // Publish the condensed feature
            let feature_msg = String { data: condensed_feature };
            match publisher.publish(feature_msg) {
                Ok(_) => println!("Published condensed feature"),
                Err(e) => println!("Failed to publish feature: {:?}", e),
            }
        }
    }
}

fn main() -> Result<()> {
    let mut executor = Context::default_from_env()?.create_basic_executor();
    let _short_term_mem_node = STMNode::new(&executor)?;
    
    println!("Short Term Memory node started. Waiting for vision system");
    executor.spin(rclrs::SpinOptions::default()).first_error()?;
    Ok(())
}
