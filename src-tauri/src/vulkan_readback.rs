//! Host-visible Vulkan staging for the NV12 export paths. Miniquad copies the
//! Y and UV textures directly into each buffer, which stores tightly packed NV12.

use anyhow::{ensure, Context, Result};
use ash::vk;
use ash::vk::Handle;
use std::cell::Cell;

#[derive(Default)]
struct Slot {
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    mapped: usize,
}

pub struct Nv12Readback {
    _entry: ash::Entry,
    device: ash::Device,
    frame_size: usize,
    slots: Vec<Slot>,
    buffer_used: Cell<bool>,
}

impl Nv12Readback {
    pub fn new(width: u32, height: u32, slot_count: usize) -> Option<Self> {
        Self::try_new(width, height, slot_count).ok()
    }

    pub fn try_new(width: u32, height: u32, slot_count: usize) -> Result<Self> {
        ensure!(
            width > 0 && height > 0 && width % 2 == 0 && height % 2 == 0,
            "NV12 readback requires positive even dimensions"
        );
        let pixels = u64::from(width) * u64::from(height);
        let bytes = pixels
            .checked_add(pixels / 2)
            .context("NV12 frame size overflow")?;
        let frame_size = usize::try_from(bytes).context("NV12 frame does not fit in memory")?;
        ensure!(
            frame_size <= isize::MAX as usize,
            "NV12 frame exceeds Rust slice size"
        );

        let context = macroquad::window::miniquad_context()
            .vulkan_context()
            .context("Vulkan readback unavailable")?;
        // Both ash versions wrap these dispatchable Vulkan handles as
        // transparent pointers. Convert to the matching handle types directly.
        let raw_instance: vk::Instance = unsafe { std::mem::transmute(context.instance.handle()) };
        let raw_device: vk::Device = unsafe { std::mem::transmute(context.device.handle()) };
        let raw_physical: vk::PhysicalDevice =
            unsafe { std::mem::transmute(context.physical_device) };
        let entry = unsafe { ash::Entry::load()? };
        let instance = unsafe { ash::Instance::load(entry.static_fn(), raw_instance) };
        let device = unsafe { ash::Device::load(&instance.fp_v1_0(), raw_device) };
        let memory_properties =
            unsafe { instance.get_physical_device_memory_properties(raw_physical) };
        let mut readback = Self {
            _entry: entry,
            device,
            frame_size,
            slots: Vec::with_capacity(slot_count.max(1)),
            buffer_used: Cell::new(false),
        };
        for _ in 0..slot_count.max(1) {
            // Register each slot before its first native allocation. Drop also
            // handles errors between creation, allocation, binding and mapping.
            readback.slots.push(Slot::default());
            let slot = readback.slots.last_mut().unwrap();
            let device = &readback.device;
            let buffer_info = vk::BufferCreateInfo::default()
                .size(bytes)
                .usage(vk::BufferUsageFlags::TRANSFER_DST)
                .sharing_mode(vk::SharingMode::EXCLUSIVE);
            slot.buffer = unsafe { device.create_buffer(&buffer_info, None) }
                .context("creating NV12 staging buffer")?;
            let requirements = unsafe { device.get_buffer_memory_requirements(slot.buffer) };
            let find_type = |flags| {
                (0..memory_properties.memory_type_count).find(|&index| {
                    requirements.memory_type_bits & (1 << index) != 0
                        && memory_properties.memory_types[index as usize]
                            .property_flags
                            .contains(flags)
                })
            };
            let coherent =
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
            let memory_type = find_type(coherent | vk::MemoryPropertyFlags::HOST_CACHED)
                .or_else(|| find_type(coherent))
                .context("no host-coherent NV12 staging memory")?;
            let allocation = vk::MemoryAllocateInfo::default()
                .allocation_size(requirements.size)
                .memory_type_index(memory_type);
            slot.memory = unsafe { device.allocate_memory(&allocation, None) }
                .context("allocating NV12 staging memory")?;
            unsafe { device.bind_buffer_memory(slot.buffer, slot.memory, 0) }
                .context("binding NV12 staging memory")?;
            slot.mapped =
                unsafe { device.map_memory(slot.memory, 0, bytes, vk::MemoryMapFlags::empty()) }
                    .context("mapping NV12 staging memory")? as usize;
        }
        Ok(readback)
    }

    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    pub fn frame_size(&self) -> usize {
        self.frame_size
    }

    pub fn buffer_raw(&self, slot: usize) -> u64 {
        self.buffer_used.set(true);
        self.slots[slot].buffer.as_raw()
    }

    /// Mapped addresses stay valid until Drop. The consumer must wait for the
    /// corresponding frame fence and finish reading before the owner is dropped.
    pub fn writer_ptrs(&self) -> Vec<usize> {
        self.slots.iter().map(|slot| slot.mapped).collect()
    }
}

impl Drop for Nv12Readback {
    fn drop(&mut self) {
        unsafe {
            if self.buffer_used.get() {
                // Offscreen rendering owns the queue on this thread. Wait for
                // submitted work even on an early return with an unsubmitted
                // frame whose fence will never signal. A lost device can still
                // have its resources destroyed.
                let _ = self.device.device_wait_idle();
            }
            for slot in &self.slots {
                if slot.mapped != 0 {
                    self.device.unmap_memory(slot.memory);
                }
                if slot.buffer != vk::Buffer::null() {
                    self.device.destroy_buffer(slot.buffer, None);
                }
                if slot.memory != vk::DeviceMemory::null() {
                    self.device.free_memory(slot.memory, None);
                }
            }
        }
    }
}

/// True when the current Vulkan context has no presentation surface.
pub fn headless_vulkan() -> bool {
    macroquad::window::miniquad_context()
        .vulkan_context()
        .is_some_and(|context| !context.has_swapchain())
}

pub fn enable_offscreen_video() -> bool {
    let Some(context) = macroquad::window::miniquad_context().vulkan_context() else {
        return false;
    };
    context.enable_offscreen_video();
    true
}
