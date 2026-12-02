//! A measurement for the cloth prototype: what many steps cost when they
//! are barriers inside one compute pass, one workgroup for each body, in
//! place of one compute pass each.
//!
//! `cargo run --release -p loose_wear --example barriers`

const SHADER: &str = r#"
struct Params { phases: u32, pad0: u32, pad1: u32, pad2: u32 }
@group(0) @binding(0) var<uniform> P: Params;
@group(0) @binding(1) var<storage, read_write> D: array<vec4<f32>>;

@compute @workgroup_size(256)
fn main(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) local: u32) {
    let first = group.x * 512u;
    for (var phase = 0u; phase < P.phases; phase++) {
        let src = first + (phase % 2u) * 256u;
        let dst = first + ((phase + 1u) % 2u) * 256u;
        let a = D[src + local];
        let b = D[src + (local + 1u) % 256u];
        let c = D[src + (local + 97u) % 256u];
        let way = b.xyz - a.xyz;
        let long = max(length(way), 1e-6);
        D[dst + local] = vec4<f32>(a.xyz + way / long * (long - c.w) * 0.25, a.w);
        storageBarrier();
    }
}
"#;

fn main() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN | wgpu::Backends::METAL | wgpu::Backends::DX12,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
    }))
    .expect("a graphics card");
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: None,
        required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
        required_limits: adapter.limits(),
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
        memory_hints: wgpu::MemoryHints::Performance,
        trace: wgpu::Trace::Off,
    }))
    .expect("a device");
    println!("{}", adapter.get_info().name);
    let most = 64usize;
    let values: Vec<f32> = (0..most * 512 * 4).map(|k| (k % 97) as f32 * 0.01).collect();
    use wgpu::util::DeviceExt;
    let data = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(&values),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let params = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: params.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: data.as_entire_binding() },
        ],
    });
    let clock = device.create_query_set(&wgpu::QuerySetDescriptor {
        label: None,
        ty: wgpu::QueryType::Timestamp,
        count: 2,
    });
    let resolved = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    for bodies in [1u32, 27, 60] {
        for phases in [1u32, 300, 1200, 2400] {
            let mut took = Vec::new();
            for _ in 0..40 {
                queue.write_buffer(&params, 0, bytemuck::cast_slice(&[phases, 0, 0, 0]));
                let mut encoder = device.create_command_encoder(&Default::default());
                {
                    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                        label: None,
                        timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                            query_set: &clock,
                            beginning_of_pass_write_index: Some(0),
                            end_of_pass_write_index: Some(1),
                        }),
                    });
                    pass.set_pipeline(&pipeline);
                    pass.set_bind_group(0, &group, &[]);
                    pass.dispatch_workgroups(bodies, 1, 1);
                }
                encoder.resolve_query_set(&clock, 0..2, &resolved, 0);
                encoder.copy_buffer_to_buffer(&resolved, 0, &staging, 0, 16);
                queue.submit([encoder.finish()]);
                staging.map_async(wgpu::MapMode::Read, .., |_| {});
                device
                    .poll(wgpu::PollType::Wait { submission_index: None, timeout: None })
                    .expect("the pass ends");
                {
                    let view = staging.get_mapped_range(..);
                    let ticks: &[u64] = bytemuck::cast_slice(&view[..]);
                    took.push(ticks[1].saturating_sub(ticks[0]) as f64 * f64::from(queue.get_timestamp_period()) * 1e-3);
                }
                staging.unmap();
            }
            took.sort_by(f64::total_cmp);
            println!("{bodies:>3} bodies, {phases:>5} steps: {:>8.1} µs (median of 40)", took[took.len() / 2]);
        }
    }
}
