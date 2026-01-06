use rclrs::*;
use sensor_msgs::msg::Image as ImageMsg;
use std_msgs::msg::String as StringMsg;
use std::sync::Arc; 

// Service types will be generated from srv/DescribeImage.srv after building
// Import will be: use observational_context_rs::srv::DescribeImage;
// For now, this is a placeholder that will work once the package is built
#[allow(unused_imports)]
use observational_context_rs::srv::DescribeImage;

struct ObservationalContextNode {
    node: Arc<Node>,
    _image_service: Arc<Service<DescribeImage>>,
}

impl ObservationalContextNode {
    fn new(executor: &Executor) -> Result<Self, RclrsError> {
        let node = executor.create_node("observational_context")?;
        
        // Create service for image description requests
        let image_service = Arc::new(node.create_service::<DescribeImage, _>(
            "describe_image",
            move |request: DescribeImage_Request| {
                Self::handle_image_request(request)
            },
        )?);
        
        Ok(ObservationalContextNode {
            node: node.into(),
            _image_service: image_service,
        })
    }
    
    fn handle_image_request(request: DescribeImage_Request) -> DescribeImage_Response {
        // Process the image and generate description
        let description = Self::process_image(&request.image);
        
        DescribeImage_Response {
            description: StringMsg { data: description },
        }
    }
    
    fn process_image(image: &ImageMsg) -> String {
        // TODO: Implement image processing function here
        // For now, return a placeholder description
        format!("Processed image: {}x{}", image.width, image.height)
    }
}

fn main() -> Result<(), RclrsError> {
    let mut executor = Context::default_from_env()?.create_basic_executor();
    let _observational_context_node = ObservationalContextNode::new(&executor)?;
    
    println!("Observational Context node started. Waiting for image description requests...");
    
    executor.spin(SpinOptions::default()).first_error()
}
