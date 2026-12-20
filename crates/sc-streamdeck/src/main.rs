use std::sync::Arc;

use futures_util::StreamExt as _;
use sc_streamdeck::{
    deck::{spawn_writer, DeckHandle, Plugin},
    log::Logger,
    outbound,
    render::art::plugin_dir,
    vsd::{self, Dock},
};
use sd_protocol::PluginArgs;
use tokio::sync::mpsc::{channel, unbounded_channel};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (mut args, extras) = PluginArgs::from_args_reporting_extras(std::env::args().skip(1))?;
    let (sink, events) = sd_protocol::connect(&args).await?;
    let dir = plugin_dir().unwrap_or_default();
    let dock = Dock::load(&dir)?;

    let (out, queue) = unbounded_channel();
    let (render_tx, render_rx) = channel(outbound::RENDER_QUEUE_DEPTH);
    // VSD Craft keeps no plugin log, so there the plugin writes its own.
    let log_file = dock.is_some().then(|| dir.join("scdock.log"));
    let logger = Arc::new(Logger::new(out.clone()).with_file(log_file));
    let (writer, events) = match dock {
        Some(mut dock) => {
            dock.adopt(&mut args);
            let (writer, events) = vsd::bridge(dock, sink, events, queue, render_rx);
            (writer, events.boxed())
        }
        None => (spawn_writer(sink, queue, render_rx), events.boxed()),
    };
    let deck = DeckHandle::new(out, Arc::clone(&logger));

    logger.info(format!(
        "sc-streamdeck {} registered as {}",
        env!("CARGO_PKG_VERSION"),
        args.plugin_uuid
    ));
    if !extras.is_empty() {
        logger.warn(format!(
            "ignoring unrecognised launch arguments: {extras:?}"
        ));
    }
    match args.parse_info() {
        Ok(info) => logger.debug(|| {
            format!(
                "Stream Deck {} on {}, {} device(s) attached",
                info.application.version.as_deref().unwrap_or("?"),
                info.application.platform,
                info.devices.len()
            )
        }),
        Err(error) => logger.warn(format!("could not read the -info argument: {error}")),
    }

    let plugin = Plugin::new(args, deck);
    let coalescer = outbound::spawn(plugin.outbox(), render_tx, Arc::clone(&logger));

    plugin.request_global_settings();
    let result = plugin.run(events).await;

    coalescer.abort();
    writer.abort();
    result
}
