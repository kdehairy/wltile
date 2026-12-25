mod layout_graph;

use tracing::{debug, trace};

use crate::{
    functions::position::layout_graph::{LayoutGraph, Node},
    wl_config::Config,
    wlr_client::{
        self,
        errors::ClientError,
        output::config_writer::{HeadUpdateRequest, UpdateRequest},
        point::Point,
    },
};

/// Lays out the outputs named in `config` according to their relation and
/// alignment, then shifts every other connected output by the same offset so
/// the whole layout stays anchored at the origin.
///
/// # Errors
///
/// Returns a [`ClientError`] if a target or its reference output is not
/// connected, if either matches several outputs, if an output has no current
/// mode to compute geometry from, if the requested relations do not describe a
/// resolvable layout, or if the compositor rejects the configuration.
///
/// # Panics
///
/// Panics if the resolved layout is empty, or if a node in the layout does not
/// correspond to a connected output — neither is reachable once the target
/// lookups above have succeeded.
pub fn exec(config: &Config, client: &wlr_client::Client) -> Result<(), ClientError> {
    debug!("received config: {config}");
    let configs = client.configurations_read_lock();
    let heads = configs.read().heads()?;

    let mut layout_graph = LayoutGraph::default();
    for target in config.targets() {
        // A `Position` always has a relation and an alignment on different
        // axes: `Position::new` is the only way to build one.
        let Some(position) = target.position.as_ref() else {
            continue;
        };
        let ref_head = heads
            .find(position.reference())?
            .ok_or("reference output does not exist")?;
        layout_graph.ensure_node(Node::try_from(ref_head)?);

        let target_head = heads
            .find(&target.name)?
            .ok_or("target output does not exist")?;
        layout_graph.add_edge_with_target(
            ref_head.name(),
            Node::try_from(target_head)?,
            position.relation(),
            position.alignment(),
        );
    }

    trace!("Layout Graph: {layout_graph}");
    layout_graph = layout_graph.apply()?;
    let offset = layout_graph.normalize_space().unwrap();

    let mut head_requests: Vec<HeadUpdateRequest> = Vec::with_capacity(layout_graph.len());
    for (node, _) in &layout_graph {
        head_requests.push(HeadUpdateRequest {
            head_id: heads.get(&node.name).unwrap().id(),
            position: Some(node.position),
            mode_id: None,
            scale: None,
            rotation: None,
            enabled: None,
        });
    }

    for head in heads.heads() {
        if layout_graph.contains(head.name()) {
            continue;
        }
        let new_position = Point(
            head.position().0.saturating_sub(offset.0),
            head.position().1.saturating_sub(offset.1),
        );
        head_requests.push(HeadUpdateRequest {
            head_id: head.id(),
            position: Some(new_position),
            mode_id: None,
            scale: None,
            rotation: None,
            enabled: None,
        });
    }

    let request = UpdateRequest {
        serial: client.configurations_read_lock().read().serial(),
        head_requests,
    };

    client.update_configurations(&request)?;
    Ok(())
}
