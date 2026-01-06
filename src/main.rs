use rclrs::*;
use sensor_msgs::msg::Image as ImageMsg;
use std_msgs::msg::String as StringMsg;
use std::sync::{Arc, Mutex};

struct ObservationalContextNode {
    node: Arc<Node>,
    image_sub: Arc<Subscription<ImageMsg>>,
    description_publisher: Arc<Publisher<StringMsg>>,
    image_data: Arc<Mutex<Option<ImageMsg>>>,
}

impl ObservationalContextNode {
    fn new(executor: &Executor) -> Result<Self, RclrsError> {
        let node = executor.create_node("observational_context")?;
        
        // Create publisher for image description
        let description_publisher = Arc::new(node.create_publisher::<StringMsg>("image_description")?);
        
        // Store image data for processing
        let image_data: Arc<Mutex<Option<ImageMsg>>> = Arc::new(Mutex::new(None));
        let image_data_clone = Arc::clone(&image_data);
        let description_publisher_clone = Arc::clone(&description_publisher);
        
        // Create subscriber for image topic
        let image_sub = node.create_subscription::<ImageMsg, _>(
            "image",
            move |msg: ImageMsg| {
                *image_data_clone.lock().unwrap() = Some(msg);
            },
        )?;
        
        Ok(ObservationalContextNode {
            node: node.into(),
            image_sub: image_sub.into(),
            description_publisher,
            image_data,
        })
    }
    
    fn process_image(&self, image: &ImageMsg) -> String {
        // TODO: Implement image processing function here
        // For now, return a placeholder description
        format!("Processed image: {}x{}", image.width, image.height)
    }
    
    fn publish_description(&self, description: String) -> Result<(), RclrsError> {
        let description_msg = StringMsg { data: description };
        self.description_publisher.publish(description_msg)?;
        Ok(())
    }
}

fn main() -> Result<(), RclrsError> {
    let mut executor = Context::default_from_env()?.create_basic_executor();
    let observational_context_node = Arc::new(ObservationalContextNode::new(&executor)?);
    let processing_node = Arc::clone(&observational_context_node);
    
    println!("Observational Context node started. Waiting for images...");
    
    // Process images in a separate thread to minimize memory usage
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(33));
        let image_guard = processing_node.image_data.lock().unwrap();
        if let Some(ref image) = *image_guard {
            let description = processing_node.process_image(image);
            if let Err(e) = processing_node.publish_description(description) {
                eprintln!("Failed to publish description: {:?}", e);
            }
        }
    });
    
    executor.spin(SpinOptions::default()).first_error()
}
