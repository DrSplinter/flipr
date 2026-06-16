use std::borrow::Cow;
use std::error::Error;
use std::fmt;
use std::num::NonZeroU64;
use std::sync::mpsc;

use super::WgpuValue;

const ENTRY_POINT: &str = "flipr_entry";

#[derive(Debug)]
pub enum WgpuError {
    RequestAdapter(wgpu::RequestAdapterError),
    RequestDevice(wgpu::RequestDeviceError),
    BufferMap(wgpu::BufferAsyncError),
    ChannelClosed,
    Poll(wgpu::PollError),
    TypeMismatch {
        expected_input_size: u64,
        actual_input_size: u64,
        expected_output_size: u64,
        actual_output_size: u64,
    },
}

impl fmt::Display for WgpuError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RequestAdapter(error) => write!(formatter, "failed to request adapter: {error}"),
            Self::RequestDevice(error) => write!(formatter, "failed to request device: {error}"),
            Self::BufferMap(error) => write!(formatter, "failed to map output buffer: {error}"),
            Self::ChannelClosed => write!(formatter, "buffer mapping callback channel closed"),
            Self::Poll(error) => write!(formatter, "failed to poll device: {error}"),
            Self::TypeMismatch {
                expected_input_size,
                actual_input_size,
                expected_output_size,
                actual_output_size,
            } => write!(
                formatter,
                "compiled function expects input/output sizes {expected_input_size}/{expected_output_size}, got {actual_input_size}/{actual_output_size}"
            ),
        }
    }
}

impl Error for WgpuError {}

impl From<wgpu::RequestAdapterError> for WgpuError {
    fn from(error: wgpu::RequestAdapterError) -> Self {
        Self::RequestAdapter(error)
    }
}

impl From<wgpu::RequestDeviceError> for WgpuError {
    fn from(error: wgpu::RequestDeviceError) -> Self {
        Self::RequestDevice(error)
    }
}

impl From<wgpu::BufferAsyncError> for WgpuError {
    fn from(error: wgpu::BufferAsyncError) -> Self {
        Self::BufferMap(error)
    }
}

impl From<wgpu::PollError> for WgpuError {
    fn from(error: wgpu::PollError) -> Self {
        Self::Poll(error)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WgpuFunctionMetadata {
    name: String,
    entry_point: String,
    input_type: String,
    output_type: String,
    input_size: u64,
    output_size: u64,
}

impl WgpuFunctionMetadata {
    fn new(
        name: String,
        input_type: String,
        output_type: String,
        input_size: u64,
        output_size: u64,
    ) -> Self {
        Self {
            name,
            entry_point: ENTRY_POINT.to_owned(),
            input_type,
            output_type,
            input_size,
            output_size,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn entry_point(&self) -> &str {
        &self.entry_point
    }

    pub fn input_type(&self) -> &str {
        &self.input_type
    }

    pub fn output_type(&self) -> &str {
        &self.output_type
    }

    pub fn input_size(&self) -> u64 {
        self.input_size
    }

    pub fn output_size(&self) -> u64 {
        self.output_size
    }
}

#[derive(Clone, Debug)]
pub struct WgpuCompiledFunction {
    metadata: WgpuFunctionMetadata,
    source: String,
    pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
}

impl WgpuCompiledFunction {
    pub(super) fn new(
        context: &WgpuContext,
        name: String,
        input_type: String,
        output_type: String,
        shader_source: String,
        input_size: u64,
        output_size: u64,
    ) -> Self {
        let shader = context
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(&format!("{name} shader")),
                source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader_source.clone())),
            });
        let bind_group_layout =
            context
                .device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some(&format!("{name} bind group layout")),
                    entries: &[
                        storage_buffer_layout_entry(0, input_size, true),
                        storage_buffer_layout_entry(1, output_size, false),
                    ],
                });
        let bind_group_layouts = [Some(&bind_group_layout)];
        let pipeline_layout =
            context
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some(&format!("{name} pipeline layout")),
                    bind_group_layouts: &bind_group_layouts,
                    immediate_size: 0,
                });
        let pipeline = context
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(&format!("{name} pipeline")),
                layout: Some(&pipeline_layout),
                module: &shader,
                entry_point: Some(ENTRY_POINT),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            });
        let metadata =
            WgpuFunctionMetadata::new(name, input_type, output_type, input_size, output_size);

        Self {
            metadata,
            source: shader_source,
            pipeline,
            bind_group_layout,
        }
    }

    pub fn metadata(&self) -> &WgpuFunctionMetadata {
        &self.metadata
    }

    pub fn name(&self) -> &str {
        self.metadata.name()
    }

    pub fn entry_point(&self) -> &str {
        self.metadata.entry_point()
    }

    pub fn input_type(&self) -> &str {
        self.metadata.input_type()
    }

    pub fn output_type(&self) -> &str {
        self.metadata.output_type()
    }

    pub fn input_size(&self) -> u64 {
        self.metadata.input_size()
    }

    pub fn output_size(&self) -> u64 {
        self.metadata.output_size()
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn pipeline(&self) -> &wgpu::ComputePipeline {
        &self.pipeline
    }

    pub fn call<Input, Output>(
        &self,
        context: &WgpuContext,
        input: Input,
    ) -> Result<Output, WgpuError>
    where
        Input: WgpuValue,
        Output: WgpuValue,
    {
        let actual_input_size = Input::wgpu_size();
        let actual_output_size = Output::wgpu_size();

        if self.input_size() != actual_input_size || self.output_size() != actual_output_size {
            return Err(WgpuError::TypeMismatch {
                expected_input_size: self.input_size(),
                actual_input_size,
                expected_output_size: self.output_size(),
                actual_output_size,
            });
        }

        let input_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(&format!("{} input", self.name())),
            size: self.input_size(),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let output_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(&format!("{} output", self.name())),
            size: self.output_size(),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let read_buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(&format!("{} readback", self.name())),
            size: self.output_size(),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let input_bytes = input.wgpu_encode();

        context.queue.write_buffer(&input_buffer, 0, &input_bytes);

        let bind_group = context
            .device
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(&format!("{} bind group", self.name())),
                layout: &self.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: input_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: output_buffer.as_entire_binding(),
                    },
                ],
            });
        let mut encoder = context
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some(&format!("{} encoder", self.name())),
            });

        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some(&format!("{} compute pass", self.name())),
                timestamp_writes: None,
            });

            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }

        encoder.copy_buffer_to_buffer(&output_buffer, 0, &read_buffer, 0, self.output_size());
        let submission = context.queue.submit([encoder.finish()]);

        context.device.poll(wgpu::PollType::Wait {
            submission_index: Some(submission),
            timeout: None,
        })?;

        let slice = read_buffer.slice(..);
        let (sender, receiver) = mpsc::channel();

        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        context.device.poll(wgpu::PollType::wait_indefinitely())?;

        receiver.recv().map_err(|_| WgpuError::ChannelClosed)??;

        let output = {
            let mapped = slice.get_mapped_range();
            Output::wgpu_decode(&mapped)
        };

        read_buffer.unmap();
        Ok(output)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct WgpuTypeDeclaration {
    name: String,
    source: String,
}

#[derive(Debug)]
pub struct WgpuContext {
    instance: wgpu::Instance,
    adapter_info: wgpu::AdapterInfo,
    device: wgpu::Device,
    queue: wgpu::Queue,
    type_declarations: Vec<WgpuTypeDeclaration>,
    functions: Vec<WgpuCompiledFunction>,
}

impl WgpuContext {
    pub fn new() -> Result<Self, WgpuError> {
        pollster::block_on(Self::new_async())
    }

    pub async fn new_async() -> Result<Self, WgpuError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await?;
        let adapter_info = adapter.get_info();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("flipr wgpu device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::Off,
            })
            .await?;

        Ok(Self {
            instance,
            adapter_info,
            device,
            queue,
            type_declarations: Vec::new(),
            functions: Vec::new(),
        })
    }

    pub fn adapter_info(&self) -> &wgpu::AdapterInfo {
        &self.adapter_info
    }

    pub fn instance(&self) -> &wgpu::Instance {
        &self.instance
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    pub fn functions(&self) -> &[WgpuCompiledFunction] {
        &self.functions
    }

    pub fn function(&self, name: &str) -> Option<&WgpuCompiledFunction> {
        self.functions
            .iter()
            .find(|function| function.name() == name)
    }

    pub fn source(&self) -> String {
        self.functions
            .iter()
            .map(|function| function.source.as_str())
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    pub(super) fn define_type(&mut self, name: String, source: String) {
        if self
            .type_declarations
            .iter()
            .any(|declaration| declaration.name == name)
        {
            return;
        }

        self.type_declarations
            .push(WgpuTypeDeclaration { name, source });
    }

    pub(super) fn define_function(&mut self, function: WgpuCompiledFunction) {
        if let Some(existing) = self
            .functions
            .iter_mut()
            .find(|existing| existing.name() == function.name())
        {
            *existing = function;
        } else {
            self.functions.push(function);
        }
    }

    pub(super) fn shader_source(
        &self,
        function_name: &str,
        input_type: &str,
        output_type: &str,
        function_source: &str,
    ) -> String {
        let mut parts = self
            .type_declarations
            .iter()
            .map(|declaration| declaration.source.as_str())
            .collect::<Vec<_>>();
        let wrapper_source = format!(
            "struct FliprInputBuffer {{\n    value: {input_type},\n}}\n\nstruct FliprOutputBuffer {{\n    value: {output_type},\n}}\n\n@group(0) @binding(0)\nvar<storage, read> flipr_input: FliprInputBuffer;\n\n@group(0) @binding(1)\nvar<storage, read_write> flipr_output: FliprOutputBuffer;\n\n{function_source}\n\n@compute @workgroup_size(1)\nfn {ENTRY_POINT}() {{\n    flipr_output.value = {function_name}(flipr_input.value);\n}}"
        );

        parts.push(&wrapper_source);
        parts.join("\n\n")
    }
}

fn storage_buffer_layout_entry(
    binding: u32,
    size: u64,
    read_only: bool,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: NonZeroU64::new(size),
        },
        count: None,
    }
}
