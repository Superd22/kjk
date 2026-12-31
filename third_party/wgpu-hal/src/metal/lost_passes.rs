//! kjk: names the passes of a command buffer that Metal stopped.
//!
//! With `KJK_NAME_LOST_PASSES=1`, Metal keeps the state of each pass while
//! the card runs it. When it stops a command buffer, one line in the log
//! gives the buffer's label and every pass in it in order, each with its
//! state. "faulted" is the pass that Metal holds responsible, "affected"
//! passes were under way beside it, and "pending" ones had not started.
//! Without the setting, command buffers are made as before.

use alloc::{format, string::String, vec::Vec};
use core::ptr::NonNull;

use objc2::{
    msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
};
use objc2_foundation::{NSArray, NSString};
use objc2_metal::{
    MTLCommandBuffer, MTLCommandBufferDescriptor, MTLCommandBufferEncoderInfoErrorKey,
    MTLCommandBufferErrorOption, MTLCommandBufferStatus, MTLCommandEncoderErrorState,
    MTLCommandQueue,
};

type Raw = ProtocolObject<dyn MTLCommandBuffer>;

/// Whether this run names the passes.
pub(super) fn wanted() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED.get_or_init(|| {
        std::env::var("KJK_NAME_LOST_PASSES").is_ok_and(|value| value.trim() == "1")
    })
}

/// A command buffer of `queue` that keeps the state of its passes.
pub(super) fn command_buffer(
    queue: &ProtocolObject<dyn MTLCommandQueue>,
    retain_references: bool,
) -> Option<Retained<Raw>> {
    let descriptor = MTLCommandBufferDescriptor::new();
    descriptor.setRetainedReferences(retain_references);
    descriptor.setErrorOptions(MTLCommandBufferErrorOption::EncoderExecutionStatus);
    queue.commandBufferWithDescriptor(&descriptor)
}

/// Has `buffer`, which is not submitted yet, say so when Metal stops it.
pub(super) fn watch(buffer: &Raw) {
    let block = block2::RcBlock::new(|buffer: NonNull<Raw>| {
        // SAFETY: Metal hands the handler the live command buffer.
        report(unsafe { buffer.as_ref() });
    });
    // SAFETY: Metal copies the block, which holds nothing.
    unsafe { buffer.addCompletedHandler(block2::RcBlock::as_ptr(&block)) };
}

fn report(buffer: &Raw) {
    if buffer.status() != MTLCommandBufferStatus::Error {
        return;
    }
    let label = |label: Option<Retained<NSString>>| match label {
        Some(label) if label.length() > 0 => format!("{label}"),
        _ => String::from("(no label)"),
    };
    let error = buffer.error();
    let why = error.as_ref().map_or_else(String::new, |error| {
        format!("{}", error.localizedDescription())
    });
    // SAFETY: the key is a constant of Metal's.
    let key = unsafe { MTLCommandBufferEncoderInfoErrorKey };
    let infos = error.and_then(|error| error.userInfo().objectForKey(key));
    let passes: Vec<String> = infos
        .as_deref()
        .and_then(|infos| infos.downcast_ref::<NSArray>())
        .map(|infos| {
            infos
                .iter()
                .map(|info: Retained<AnyObject>| {
                    // SAFETY: Metal's array holds `MTLCommandBufferEncoderInfo`
                    // objects, which have these two properties.
                    let (name, state): (Option<Retained<NSString>>, MTLCommandEncoderErrorState) =
                        unsafe { (msg_send![&*info, label], msg_send![&*info, errorState]) };
                    let state = match state {
                        MTLCommandEncoderErrorState::Completed => "completed",
                        MTLCommandEncoderErrorState::Affected => "affected",
                        MTLCommandEncoderErrorState::Pending => "pending",
                        MTLCommandEncoderErrorState::Faulted => "faulted",
                        _ => "unknown",
                    };
                    format!("{}: {state}", label(name))
                })
                .collect()
        })
        .unwrap_or_default();
    log::error!(
        "Metal stopped the command buffer {}: {why}. Its passes: {}",
        label(buffer.label()),
        if passes.is_empty() {
            String::from("not given")
        } else {
            passes.join(", ")
        }
    );
}
