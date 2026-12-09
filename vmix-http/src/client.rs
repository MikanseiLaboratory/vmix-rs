use crate::traits::VmixApiClient;
use anyhow::Result;
use async_trait::async_trait;
use shiguredo_http11::{Request, ResponseDecoder};
use std::{collections::HashMap, net::SocketAddr, time::Duration};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;
use urlencoding::encode;
use vmix_core::{Replay, ReplayEvents, Vmix};
use vmix_tcp::{InputNumber, TallyData};

#[derive(Debug, Clone)]
pub struct HttpVmixClient {
    host: String,
    port: u16,
    request_timeout: Duration,
}

impl HttpVmixClient {
    pub fn new(addr: SocketAddr, request_timeout: Duration) -> Self {
        Self {
            host: addr.ip().to_string(),
            port: addr.port(),
            request_timeout,
        }
    }

    pub fn new_with_host_port(host: &str, port: u16, request_timeout: Duration) -> Self {
        Self {
            host: host.to_string(),
            port,
            request_timeout,
        }
    }

    async fn send_request(
        &self,
        path: &str,
        query_params: &HashMap<String, String>,
    ) -> Result<Vec<u8>> {
        // Build query string
        let mut query_parts = Vec::new();
        for (key, value) in query_params {
            query_parts.push(format!("{}={}", encode(key), encode(value)));
        }
        let query_string = if query_parts.is_empty() {
            String::new()
        } else {
            format!("?{}", query_parts.join("&"))
        };

        let uri = format!("{}{}", path, query_string);

        // Create HTTP request
        let request = Request::new("GET", &uri)?
            .header("Host", &format!("{}:{}", self.host, self.port))?
            .header("Connection", "close")?;

        // Encode request
        let request_bytes = request.encode()?;

        // Connect to server
        let addr = format!("{}:{}", self.host, self.port);
        let mut stream = timeout(self.request_timeout, TcpStream::connect(&addr)).await??;

        // Send request
        stream.write_all(&request_bytes).await?;
        stream.flush().await?;

        // Read and decode the full response (headers + body)
        let mut decoder = ResponseDecoder::new();
        let mut temp_buffer = [0u8; 8192];
        let response = loop {
            let n = timeout(self.request_timeout, stream.read(&mut temp_buffer)).await??;
            if n == 0 {
                // Close-delimited bodies complete only after EOF is marked.
                decoder.mark_eof();
                break decoder
                    .decode()?
                    .ok_or_else(|| anyhow::anyhow!("Failed to decode response"))?;
            }

            decoder.feed(&temp_buffer[..n])?;
            if let Some(response) = decoder.decode()? {
                break response;
            }
        };

        // Check status code
        if !(200..300).contains(&response.status_code()) {
            let body = String::from_utf8_lossy(response.body_bytes().unwrap_or_default())
                .trim()
                .to_string();
            return Err(anyhow::anyhow!(
                "HTTP request failed with status: {}: {}",
                response.status_code(),
                body
            ));
        }

        Ok(response.body_bytes().unwrap_or_default().to_vec())
    }

    pub async fn execute_function(
        &self,
        function: &str,
        params: &HashMap<String, String>,
    ) -> Result<()> {
        let mut query_params = HashMap::new();
        query_params.insert("Function".to_string(), function.to_string());
        query_params.extend(params.clone());

        self.send_request("/api", &query_params).await?;
        Ok(())
    }

    pub async fn get_xml_state(&self) -> Result<Vmix> {
        let body = self.send_request("/api", &HashMap::new()).await?;
        let xml_text = String::from_utf8(body)?;
        let vmix_data: Vmix = vmix_core::from_str(&xml_text)?;
        Ok(vmix_data)
    }

    /// Get the current Replay session state (`/ReplayAPI/`, vMix 30+)
    pub async fn get_replay_state(&self) -> Result<Replay> {
        let body = self.send_request("/ReplayAPI", &HashMap::new()).await?;
        let xml_text = String::from_utf8(body)?;
        let replay = vmix_core::replay_from_str(&xml_text)?;
        Ok(replay)
    }

    /// Get every event of the current Replay session (`/ReplayEventsAPI/`, vMix 30+)
    pub async fn get_replay_events(&self) -> Result<ReplayEvents> {
        let body = self
            .send_request("/ReplayEventsAPI", &HashMap::new())
            .await?;
        let xml_text = String::from_utf8(body)?;
        let events = vmix_core::replay_events_from_str(&xml_text)?;
        Ok(events)
    }

    pub async fn get_tally_data(&self) -> Result<HashMap<InputNumber, TallyData>> {
        // HTTP API doesn't have direct TALLY command, so we need to derive it from XML state
        // This simulates the TCP TALLY response by analyzing the XML state
        let vmix_state = self.get_xml_state().await?;
        let mut tally_map = HashMap::new();

        // Parse active and preview inputs to determine tally states
        let active_input: InputNumber = vmix_state.active.parse().unwrap_or(0);
        let preview_input: InputNumber = vmix_state.preview.parse().unwrap_or(0);

        // Populate tally data for all inputs (up to 1000 as per vMix spec)
        for input in &vmix_state.inputs.input {
            let input_number: InputNumber = input.number.parse().unwrap_or(0);

            let tally_state = if input_number == active_input {
                TallyData::PROGRAM
            } else if input_number == preview_input {
                TallyData::PREVIEW
            } else {
                TallyData::OFF
            };

            tally_map.insert(input_number, tally_state);
        }

        Ok(tally_map)
    }

    pub async fn is_connected(&self) -> bool {
        self.send_request("/api", &HashMap::new()).await.is_ok()
    }

    pub async fn get_active_input(&self) -> Result<InputNumber> {
        let vmix_data = self.get_xml_state().await?;
        Ok(vmix_data.active.parse().unwrap_or(0))
    }

    pub async fn get_preview_input(&self) -> Result<InputNumber> {
        let vmix_data = self.get_xml_state().await?;
        Ok(vmix_data.preview.parse().unwrap_or(0))
    }

    pub fn get_base_url(&self) -> String {
        format!("http://{}:{}/api", self.host, self.port)
    }
}

// Helper function for common vMix functions
impl HttpVmixClient {
    pub async fn cut(&self) -> Result<()> {
        self.execute_function("Cut", &HashMap::new()).await
    }

    pub async fn fade(&self, duration_ms: Option<u32>) -> Result<()> {
        let mut params = HashMap::new();
        if let Some(duration) = duration_ms {
            params.insert("Duration".to_string(), duration.to_string());
        }
        self.execute_function("Fade", &params).await
    }

    pub async fn preview_input(&self, input: InputNumber) -> Result<()> {
        let mut params = HashMap::new();
        params.insert("Input".to_string(), input.to_string());
        self.execute_function("PreviewInput", &params).await
    }

    pub async fn active_input(&self, input: InputNumber) -> Result<()> {
        let mut params = HashMap::new();
        params.insert("Input".to_string(), input.to_string());
        self.execute_function("ActiveInput", &params).await
    }

    pub async fn set_text(
        &self,
        input: InputNumber,
        selected_name: &str,
        value: &str,
    ) -> Result<()> {
        let mut params = HashMap::new();
        params.insert("Input".to_string(), input.to_string());
        params.insert("SelectedName".to_string(), selected_name.to_string());
        params.insert("Value".to_string(), value.to_string());
        self.execute_function("SetText", &params).await
    }

    pub async fn start_recording(&self) -> Result<()> {
        self.execute_function("StartRecording", &HashMap::new())
            .await
    }

    pub async fn stop_recording(&self) -> Result<()> {
        self.execute_function("StopRecording", &HashMap::new())
            .await
    }

    pub async fn start_streaming(&self) -> Result<()> {
        self.execute_function("StartStreaming", &HashMap::new())
            .await
    }

    pub async fn stop_streaming(&self) -> Result<()> {
        self.execute_function("StopStreaming", &HashMap::new())
            .await
    }
}

// HttpVmixClientはマルチスレッド環境で安全に使用できる
unsafe impl Send for HttpVmixClient {}
unsafe impl Sync for HttpVmixClient {}

#[async_trait]
impl VmixApiClient for HttpVmixClient {
    async fn execute_function(
        &self,
        function: &str,
        params: &HashMap<String, String>,
    ) -> Result<()> {
        self.execute_function(function, params).await
    }

    async fn get_xml_state(&self) -> Result<Vmix> {
        self.get_xml_state().await
    }

    async fn get_replay_state(&self) -> Result<Replay> {
        self.get_replay_state().await
    }

    async fn get_replay_events(&self) -> Result<ReplayEvents> {
        self.get_replay_events().await
    }

    async fn get_tally_data(&self) -> Result<HashMap<InputNumber, TallyData>> {
        self.get_tally_data().await
    }

    async fn is_connected(&self) -> bool {
        self.is_connected().await
    }

    async fn get_active_input(&self) -> Result<InputNumber> {
        self.get_active_input().await
    }

    async fn get_preview_input(&self) -> Result<InputNumber> {
        self.get_preview_input().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// Serve a single canned HTTP/1.1 response and return the bound port.
    fn serve_once(status: u16, body: &'static str) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let response = format!(
            "HTTP/1.1 {status} X\r\nContent-Type: text/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accept");
            let mut buffer = [0u8; 2048];
            let _ = socket.read(&mut buffer);
            socket.write_all(response.as_bytes()).expect("write");
            socket.flush().expect("flush");
        });
        port
    }

    fn client(port: u16) -> HttpVmixClient {
        HttpVmixClient::new_with_host_port("127.0.0.1", port, Duration::from_secs(5))
    }

    const REPLAY_XML: &str = r#"<replay live="False" recording="False" channelMode="AB" events="1" eventsA="1" eventsB="1" camera="1" cameraA="1" cameraB="1" speed="1" speedA="1" speedB="1"><timecode>0001-01-01T00:00:00.000</timecode><timecodeA>0001-01-01T00:00:00.000</timecodeA><timecodeB>0001-01-01T00:00:00.000</timecodeB><channel name="A"><events>1</events><playing>False</playing><camera>1</camera><clips /><remaining /><id /><in /><out /><timecode>00:00:00.00</timecode><speed>100%</speed><tag /></channel></replay>"#;

    const REPLAY_EVENTS_XML: &str =
        r#"<events><list number="1" name="" /><list number="2" name="" /></events>"#;

    #[tokio::test]
    async fn reads_replay_state() {
        let port = serve_once(200, REPLAY_XML);
        let replay = client(port).get_replay_state().await.expect("replay");
        assert_eq!(replay.channel_mode, "AB");
        assert_eq!(
            replay.channel_by_name("A").map(|c| c.name.as_str()),
            Some("A")
        );
    }

    #[tokio::test]
    async fn reads_replay_events() {
        let port = serve_once(200, REPLAY_EVENTS_XML);
        let events = client(port).get_replay_events().await.expect("events");
        assert_eq!(events.list.len(), 2);
    }

    #[tokio::test]
    async fn reports_replay_input_missing() {
        let port = serve_once(500, "Replay Input not found");
        let error = client(port)
            .get_replay_state()
            .await
            .expect_err("no replay input");
        assert!(error.to_string().contains("500"));
        assert!(error.to_string().contains("Replay Input not found"));
    }
}
