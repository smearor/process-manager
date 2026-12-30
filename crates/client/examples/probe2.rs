use futures::StreamExt;
use process_manager_client::model::*;
use process_manager_client::*;

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter("graphql-ws-client=trace,process_manager_client=trace")
        .init();
    let client = ProcessManagerClient::new(Endpoint::resolve(None))?;
    eprintln!("subscribing...");
    let mut events = Box::pin(client.events(&ProcessEventsFilter::all()).await?);
    eprintln!("subscribed");
    let id = client
        .start_process(
            &Label::new("probe2"),
            &StartProcessArgs {
                command: "sleep".into(),
                args: Some(vec!["60".into()]),
                ..Default::default()
            },
        )
        .await?;
    eprintln!("started id={}", id.raw());
    for _ in 0..2 {
        match events.next().await {
            Some(Ok(ProcessEvent::Domain { kind, data, .. })) => println!("event: {kind:?} label={} pid={}", data.label.as_str(), data.pid),
            other => println!("other: {other:?}"),
        }
    }
    println!("shutdown: {}", client.shutdown().await?);
    Ok(())
}
