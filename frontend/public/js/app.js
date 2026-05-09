const API_BASE = "/api";

// State
let state = {
  isLogin: true,
  currentUser: null,   // { user_id, tenant_id, email, role }
  tenantSlug: "",      // kept separately so it survives page-level auth state resets
  currentEdgeId: null,
  currentEdgeName: null,
};

// DOM Elements
const els = {
	navMenu: document.getElementById("nav-menu"),
	btnLogout: document.getElementById("btn-logout"),
	btnDashboard: document.getElementById("btn-dashboard"),

	authSection: document.getElementById("auth-section"),
	authTitle: document.getElementById("auth-title"),
	authForm: document.getElementById("auth-form"),
	authSubmit: document.getElementById("auth-submit"),
	authToggleLink: document.getElementById("auth-toggle-link"),
	authToggleText: document.getElementById("auth-toggle-text"),

	dashboardSection: document.getElementById("dashboard-section"),
	edgesContainer: document.getElementById("edges-container"),
	btnShowCreateEdge: document.getElementById("btn-show-create-edge"),
	createEdgePanel: document.getElementById("create-edge-panel"),
	createEdgeForm: document.getElementById("create-edge-form"),
	btnCancelCreateEdge: document.getElementById("btn-cancel-create-edge"),

	// Dashboard-level PIN generation
	btnDashboardGeneratePin: document.getElementById(
		"btn-dashboard-generate-pin",
	),
	dashboardPinDisplay: document.getElementById("dashboard-pin-display"),
	dashboardPinText: document.getElementById("dashboard-pin-text"),

	// User management
	btnShowCreateUser: document.getElementById("btn-show-create-user"),
	createUserPanel: document.getElementById("create-user-panel"),
	createUserForm: document.getElementById("create-user-form"),
	btnCancelCreateUser: document.getElementById("btn-cancel-create-user"),

	edgeDetailsSection: document.getElementById("edge-details-section"),
	currentEdgeName: document.getElementById("current-edge-name"),
	btnBackDashboard: document.getElementById("btn-back-dashboard"),
	devicesContainer: document.getElementById("devices-container"),

	btnShowCreateDevice: document.getElementById("btn-show-create-device"),
	createDevicePanel: document.getElementById("create-device-panel"),
	createDeviceForm: document.getElementById("create-device-form"),
	btnCancelCreateDevice: document.getElementById("btn-cancel-create-device"),

	btnShowEdgeConfig: document.getElementById("btn-show-edge-config"),
	edgeConfigPanel: document.getElementById("edge-config-panel"),
	edgeConfigForm: document.getElementById("edge-config-form"),
	btnCancelEdgeConfig: document.getElementById("btn-cancel-edge-config"),
	edgeConfigMqtt: document.getElementById("edge-config-mqtt"),
	edgeConfigBackend: document.getElementById("edge-config-backend"),
	edgeConfigBuffer: document.getElementById("edge-config-buffer"),
	edgeConfigRetry: document.getElementById("edge-config-retry"),
	edgeConfigBackoff: document.getElementById("edge-config-backoff"),
	edgeConfigHeartbeat: document.getElementById("edge-config-heartbeat"),

	configDevicePanel: document.getElementById("config-device-panel"),
	configDeviceForm: document.getElementById("config-device-form"),
	btnCancelConfigDevice: document.getElementById("btn-cancel-config-device"),
	configDeviceTitle: document.getElementById("config-device-title"),
	configDeviceId: document.getElementById("config-device-id"),

	sensorDetailsSection: document.getElementById("sensor-details-section"),
	btnBackEdge: document.getElementById("btn-back-edge"),
	currentSensorName: document.getElementById("current-sensor-name"),
	currentSensorType: document.getElementById("current-sensor-type"),
	sensorLatestValue: document.getElementById("sensor-latest-value"),
	sensorChart: document.getElementById("sensor-chart"),
};

let activeChart = null;

// --- Online/Offline helpers ---
// Edge/device is considered online if last_seen is within the last 2 minutes
function isOnline(lastSeenStr) {
  if (!lastSeenStr) return false;
  const diff = Date.now() - new Date(lastSeenStr).getTime();
  return diff < 2 * 60 * 1000; // 2 minutes
}

function formatRelativeTime(dateStr) {
  if (!dateStr) return 'Never';
  const diff = Math.floor((Date.now() - new Date(dateStr).getTime()) / 1000);
  if (diff < 10) return 'Just now';
  if (diff < 60) return `${diff}s ago`;
  if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
  return new Date(dateStr).toLocaleDateString();
}

// --- Toast notifications ---
function showToast(message, type = "success") {
  const toast = document.createElement("div");
  toast.className = `toast toast-${type}`;
  toast.textContent = message;
  document.body.appendChild(toast);
  requestAnimationFrame(() => toast.classList.add("show"));
  setTimeout(() => {
    toast.classList.remove("show");
    setTimeout(() => toast.remove(), 400);
  }, 3500);
}

// --- Initialization ---
async function init() {
  setupEventListeners();
  await checkAuth();
}

// --- Event Listeners ---
function setupEventListeners() {
  // Auth toggle
		els.authToggleLink.addEventListener("click", (e) => {
			e.preventDefault();
			state.isLogin = !state.isLogin;
			els.authTitle.textContent = state.isLogin ? "Login" : "Register";
			els.authSubmit.textContent = state.isLogin ? "Sign In" : "Create Account";
			els.authToggleText.textContent = state.isLogin
				? "Don't have an account?"
				: "Already have an account?";
			els.authToggleLink.textContent = state.isLogin
				? "Register here"
				: "Login here";
		});

		// Auth form submit
		els.authForm.addEventListener("submit", async (e) => {
			e.preventDefault();
			const email = document.getElementById("email").value;
			const tenant = document.getElementById("tenant").value;
			const password = document.getElementById("password").value;
			const endpoint = state.isLogin ? "/auth/login" : "/auth/register";

			try {
				els.authSubmit.textContent = "Please wait...";
				const res = await fetch(`${API_BASE}${endpoint}`, {
					method: "POST",
					headers: { "Content-Type": "application/json" },
					body: JSON.stringify({ email, tenant, password }),
				});
				if (!res.ok) throw new Error(await res.text());
				await checkAuth();
			} catch (err) {
				showToast(`Authentication failed: ${err.message}`, "error");
			} finally {
				els.authSubmit.textContent = state.isLogin
					? "Sign In"
					: "Create Account";
			}
		});

		// Logout
		els.btnLogout.addEventListener("click", async () => {
			await fetch(`${API_BASE}/auth/logout`, { method: "POST" });
			state.currentUser = null;
			showView("auth");
			els.navMenu.classList.add("hidden");
		});

		// Dashboard nav
		els.btnDashboard.addEventListener("click", loadDashboard);

		// ---- Dashboard: Generate Onboarding PIN (no edge needed) ----
		els.btnDashboardGeneratePin.addEventListener("click", async () => {
			try {
				const res = await fetch(`${API_BASE}/edges/onboarding/pins`, {
					method: "POST",
					headers: { "Content-Type": "application/json" },
					body: JSON.stringify({ expires_in_minutes: 15 }),
				});
				if (!res.ok) throw new Error(await res.text());
				const data = await res.json();
				els.dashboardPinText.textContent = `PIN: ${data.pin_code}  (expires in 15 min)`;
				els.dashboardPinDisplay.classList.remove("hidden");
			} catch (err) {
				showToast(err.message, "error");
			}
		});

		// ---- Dashboard: Create User Panel ----
		els.btnShowCreateUser.addEventListener("click", () => {
			els.createUserPanel.classList.remove("hidden");
			els.createEdgePanel.classList.add("hidden");
		});
		els.btnCancelCreateUser.addEventListener("click", () =>
			els.createUserPanel.classList.add("hidden"),
		);
		els.createUserForm.addEventListener("submit", async (e) => {
			e.preventDefault();
			const email = document.getElementById("new-user-email").value;
			const password = document.getElementById("new-user-password").value;
			const role = document.getElementById("new-user-role").value;

			try {
				const res = await fetch(`${API_BASE}/auth/createUser`, {
					method: "POST",
					headers: { "Content-Type": "application/json" },
					body: JSON.stringify({
						email,
						password,
						role,
						tenant: state.tenantSlug || state.currentUser?.tenant || "",
					}),
				});
				if (!res.ok) throw new Error(await res.text());
				els.createUserPanel.classList.add("hidden");
				els.createUserForm.reset();
				showToast(`User "${email}" created successfully as ${role}`);
			} catch (err) {
				showToast(err.message, "error");
			}
		});

		// ---- Edge Creation ----
		els.btnShowCreateEdge.addEventListener("click", () => {
			els.createEdgePanel.classList.remove("hidden");
			els.createUserPanel.classList.add("hidden");
		});
		els.btnCancelCreateEdge.addEventListener("click", () =>
			els.createEdgePanel.classList.add("hidden"),
		);
		els.createEdgeForm.addEventListener("submit", async (e) => {
			e.preventDefault();
			const name = document.getElementById("edge-name").value;
			try {
				const res = await fetch(`${API_BASE}/edges`, {
					method: "POST",
					headers: { "Content-Type": "application/json" },
					body: JSON.stringify({ name }),
				});
				if (!res.ok) throw new Error(await res.text());
				els.createEdgePanel.classList.add("hidden");
				els.createEdgeForm.reset();
				showToast(`Edge "${name}" created!`);
				loadDashboard();
			} catch (err) {
				showToast(err.message, "error");
			}
		});

		// ---- Edge Details & Devices ----
		els.btnBackDashboard.addEventListener("click", loadDashboard);

		// ---- Device Creation ----
		els.btnShowCreateDevice.addEventListener("click", () =>
			els.createDevicePanel.classList.remove("hidden"),
		);
		els.btnCancelCreateDevice.addEventListener("click", () =>
			els.createDevicePanel.classList.add("hidden"),
		);
		els.createDeviceForm.addEventListener("submit", async (e) => {
			e.preventDefault();
			const name = document.getElementById("device-name").value;
			const type_ = document.getElementById("device-type").value;
			
			if (!state.currentEdgeId) {
				showToast("No edge selected", "error");
				return;
			}
			
			try {
				// Correct route: POST /api/edges/{edge_id}/devices
				const res = await fetch(
					`${API_BASE}/edges/${state.currentEdgeId}/devices`,
					{
						method: "POST",
						headers: { "Content-Type": "application/json" },
						body: JSON.stringify({ name, type_ }),
					},
				);
				
				if (!res.ok) {
					const contentType = res.headers.get("content-type");
					let errorMsg = `HTTP ${res.status}`;
					if (contentType?.includes("application/json")) {
						const errorData = await res.json();
						errorMsg = errorData.error || errorMsg;
					} else {
						errorMsg = (await res.text()) || errorMsg;
					}
					throw new Error(errorMsg);
				}
				
				els.createDevicePanel.classList.add("hidden");
				els.createDeviceForm.reset();
				showToast(`Device "${name}" added!`);
				loadEdgeDetails(state.currentEdgeId, state.currentEdgeName);
			} catch (err) {
				console.error("Device creation error:", err);
				showToast(err.message || "Failed to add device", "error");
			}
		});

		// ---- Device Config ----
		els.btnCancelConfigDevice.addEventListener("click", () =>
			els.configDevicePanel.classList.add("hidden"),
		);
		els.configDeviceForm.addEventListener("submit", async (e) => {
			e.preventDefault();
			const deviceId = els.configDeviceId.value;
			const protocol = document.getElementById("config-protocol").value;
			const host = document.getElementById("config-host").value;
			const port =
				parseInt(document.getElementById("config-port").value) || null;
			const register_address = parseInt(
				document.getElementById("config-reg-addr").value,
			);
			const register_type = document.getElementById("config-reg-type").value;
			const metric = document.getElementById("config-metric").value;
			const sampling_interval_sec = parseInt(
				document.getElementById("config-interval").value,
			);
			const aggregation = document.getElementById("config-aggregation").value;
			const unit = document.getElementById("config-unit").value;
			const reporting_interval_sec = parseInt(
				document.getElementById("config-reporting-interval").value,
			);

			try {
				// Correct route: POST /api/devices/{device_id}/config
				const res = await fetch(`${API_BASE}/devices/${deviceId}/config`, {
					method: "POST",
					headers: { "Content-Type": "application/json" },
					body: JSON.stringify({
						protocol,
						host,
						port,
						register_address,
						register_type,
						metric,
						aggregation,
						unit,
						sampling_interval_sec,
						reporting_interval_sec,
					}),
				});
				if (!res.ok) throw new Error(await res.text());
				els.configDevicePanel.classList.add("hidden");
				els.configDeviceForm.reset();
				showToast("Device configuration saved!");
			} catch (err) {
				showToast(err.message, "error");
			}
		});

		if (els.btnShowEdgeConfig) {
			// Edge Config UI
			els.btnShowEdgeConfig.addEventListener("click", async () => {
				// Load existing edge config if available
				try {
					const res = await fetch(
						`${API_BASE}/edges/${state.currentEdgeId}/config`,
					);
					if (res.ok) {
						const cfg = await res.json();
						els.edgeConfigMqtt.value = cfg.mqtt_broker_url || "";
						els.edgeConfigBackend.value = cfg.backend_url || "";
						els.edgeConfigBuffer.value = cfg.buffer_size || 100;
						els.edgeConfigRetry.value = cfg.retry_attempts || 3;
						els.edgeConfigBackoff.value = cfg.retry_backoff_ms || 500;
						els.edgeConfigHeartbeat.value = cfg.heartbeat_interval_sec || 30;
					}
				} catch (err) {}

				els.edgeConfigPanel.classList.remove("hidden");
				els.edgeConfigPanel.scrollIntoView({ behavior: "smooth" });
			});

			els.btnCancelEdgeConfig.addEventListener("click", () =>
				els.edgeConfigPanel.classList.add("hidden"),
			);

			els.edgeConfigForm.addEventListener("submit", async (e) => {
				e.preventDefault();
				const mqtt_broker_url = els.edgeConfigMqtt.value;
				const backend_url = els.edgeConfigBackend.value;
				const buffer_size = parseInt(els.edgeConfigBuffer.value) || 100;
				const retry_attempts = parseInt(els.edgeConfigRetry.value) || 3;
				const retry_backoff_ms = parseInt(els.edgeConfigBackoff.value) || 500;
				const heartbeat_interval_sec =
					parseInt(els.edgeConfigHeartbeat.value) || null;

				try {
					// Try to create, fallback to patch
					let method = "POST";
					let url = `${API_BASE}/edges/${state.currentEdgeId}/config`;
					const res = await fetch(url, {
						method,
						headers: { "Content-Type": "application/json" },
						body: JSON.stringify({
							mqtt_broker_url,
							backend_url,
							buffer_size,
							retry_attempts,
							retry_backoff_ms,
							heartbeat_interval_sec,
						}),
					});

					if (res.status === 409) {
						// already exists -> update
						const res2 = await fetch(url, {
							method: "PATCH",
							headers: { "Content-Type": "application/json" },
							body: JSON.stringify({
								mqtt_broker_url,
								backend_url,
								buffer_size,
								retry_attempts,
								retry_backoff_ms,
								heartbeat_interval_sec,
							}),
						});
						if (!res2.ok) throw new Error(await res2.text());
					} else if (!res.ok) {
						throw new Error(await res.text());
					}

					els.edgeConfigPanel.classList.add("hidden");
					showToast("Edge configuration saved!");
				} catch (err) {
					showToast(err.message, "error");
				}
			});
		}
}

// --- Views ---
function showView(viewName) {
  els.authSection.classList.add("hidden");
  els.dashboardSection.classList.add("hidden");
  els.edgeDetailsSection.classList.add("hidden");

  if (viewName === "auth") els.authSection.classList.remove("hidden");
  if (viewName === "dashboard") els.dashboardSection.classList.remove("hidden");
  if (viewName === "edge") els.edgeDetailsSection.classList.remove("hidden");
}

async function checkAuth() {
  try {
    const res = await fetch(`${API_BASE}/auth/me`);
    if (res.ok) {
      const user = await res.json();
      state.currentUser = user;
      els.navMenu.classList.remove("hidden");
      updateUIForRole(user.role);
      loadDashboard();
    } else {
      showView("auth");
    }
  } catch {
    showView("auth");
  }
}

function updateUIForRole(role) {
  // Only admins can generate PINs and create users
		const adminOnly = document.querySelectorAll(".admin-only");
		adminOnly.forEach((el) => {
			if (role === "Admin") {
				el.classList.remove("hidden");
			} else {
				el.classList.add("hidden");
			}
		});

		if (role === "Viewer") {
			// Operators and admins can add devices, viewers cannot.
			els.btnShowCreateDevice.classList.add("hidden");
		} else {
			els.btnShowCreateDevice.classList.remove("hidden");
		}
}

// Capture tenant slug before auth form submits so it's available post-login
document.getElementById("auth-form").addEventListener("submit", () => {
  const tenant = document.getElementById("tenant").value;
  if (tenant) {
    state.tenantSlug = tenant;
  }
}, { capture: true });

async function loadDashboard() {
  showView("dashboard");
  state.currentEdgeId = null;
  els.dashboardPinDisplay.classList.add("hidden");
  els.createEdgePanel.classList.add("hidden");
  els.createUserPanel.classList.add("hidden");
  els.edgesContainer.innerHTML = `<div class="loading-spinner"></div>`;

  try {
    const res = await fetch(`${API_BASE}/edges`);
    if (!res.ok) throw new Error("Failed to load edges");
    const edges = await res.json();

    if (edges.length === 0) {
      els.edgesContainer.innerHTML =
        '<p class="empty-state">No edges found. Create one to get started.</p>';
      return;
    }

    els.edgesContainer.innerHTML = edges
      .map(
        (edge) => {
          const edgeStatusLabel = edge.status === 0
            ? '<span class="status-badge status-0">⬤ Bootstrapping</span>'
            : edge.status === 2
              ? '<span class="status-badge status-2">○ Offline</span>'
              : `<span class="status-badge status-1 conn-online">● Online</span>`;
          return `
        <div class="glass-panel item-card" data-edge-id="${edge.id}" onclick="loadEdgeDetails(${edge.id}, '${edge.name}')">
          <div class="card-header-row">
            <h4>${edge.name}</h4>
            <button class="icon-btn danger-icon admin-only" 
              onclick="deleteEdge(event, ${edge.id}, '${edge.name}')" 
              title="Delete edge">✕</button>
          </div>
          <p>UUID: <span class="mono">${edge.uuid.split("-")[0]}...</span></p>
          ${edgeStatusLabel}
          <p class="ts" data-lastseen="${edge.last_seen}">Last seen: ${formatRelativeTime(edge.last_seen)}</p>
        </div>
      `;
        }
      )
      .join("");

    // Re-apply role-based visibility after rendering
    if (state.currentUser) updateUIForRole(state.currentUser.role);
  } catch (err) {
    els.edgesContainer.innerHTML = `<p class="error-state">Error: ${err.message}</p>`;
  }
}

// ---- Delete Edge ----
window.deleteEdge = async function (event, edgeId, edgeName) {
  event.stopPropagation(); // Don't trigger loadEdgeDetails
  if (!confirm(`Delete edge "${edgeName}"? This cannot be undone.`)) return;
  try {
    const res = await fetch(`${API_BASE}/edges/${edgeId}`, {
      method: "DELETE",
    });
    if (!res.ok) throw new Error(await res.text());
    showToast(`Edge "${edgeName}" deleted`);
    loadDashboard();
  } catch (err) {
    showToast(err.message, "error");
  }
};

// ---- Edge Details ----
window.loadEdgeDetails = async function (id, name) {
  state.currentEdgeId = id;
  state.currentEdgeName = name;
  els.currentEdgeName.textContent = name;
  els.createDevicePanel.classList.add("hidden");
  els.configDevicePanel.classList.add("hidden");
  showView("edge");

  // Fetch edge status
		try {
			const edgeRes = await fetch(`${API_BASE}/edges/${id}`);
			if (edgeRes.ok) {
				const edge = await edgeRes.json();
				const statusDisplay = document.getElementById("edge-status-display");

				if (edge.status === 1) {
					statusDisplay.innerHTML =
						'<span class="status-badge status-1 conn-online">● Online</span>';
				} else if (edge.status === 2) {
					statusDisplay.innerHTML = `
          <div class="status-row">
            <span class="status-badge status-2">○ Offline</span>
            <span class="ts">Last seen: ${formatRelativeTime(edge.last_seen)}</span>
          </div>
        `;
				} else {
					// status 0 = Bootstrapping
					statusDisplay.innerHTML = `
          <div class="status-row">
            <span class="status-badge status-0">⬤ Bootstrapping</span>
            <button class="secondary-btn btn-sm admin-only" onclick="activateEdge(event, ${id})">Activate</button>
          </div>
        `;
				}

				// Re-apply role visibility
				if (state.currentUser) updateUIForRole(state.currentUser.role);
			}
		} catch (err) {
			console.error("Failed to load edge status:", err);
		}

  els.devicesContainer.innerHTML = `<div class="loading-spinner"></div>`;
  try {
    // Correct route: GET /api/edges/{edge_id}/devices
    const res = await fetch(`${API_BASE}/edges/${id}/devices`);
    if (!res.ok) throw new Error("Failed to load devices");
    const devices = await res.json();

    if (devices.length === 0) {
      els.devicesContainer.innerHTML =
        '<p class="empty-state">No devices connected yet.</p>';
      return;
    }

    els.devicesContainer.innerHTML = devices
					.map(
						(dev) => {
          const online = isOnline(dev.last_seen);
          return `
        <div class="glass-panel item-card" data-device-id="${dev.id}">
          <div class="card-header-row">
            <h4>${dev.name}</h4>
            <button class="icon-btn danger-icon admin-only"
              onclick="deleteDevice(event, ${dev.id}, '${dev.name}')"
              title="Delete device">✕</button>
          </div>
          <p>Type: <span class="tag-inline">${dev.type_}</span></p>
          <p>UUID: <span class="mono">${dev.uuid.split("-")[0]}...</span></p>
          <span class="conn-badge ${online ? 'conn-online' : 'conn-offline'}">
            ${online ? '● Online' : '○ Offline'}
          </span>
          <p>Latest: <span id="metric-${dev.id}">—</span></p>
          <div class="btn-row mt-1">
            <button class="primary-btn btn-sm" onclick="openSensorDetails(${dev.id}, '${dev.name}', '${dev.type_}')">📈 View</button>
            <button class="secondary-btn btn-sm admin-only" onclick="openDeviceConfig(${dev.id}, '${dev.name}')">⚙ Configure</button>
          </div>
          <p class="ts mt-1" data-lastseen="${dev.last_seen}">Last seen: ${formatRelativeTime(dev.last_seen)}</p>
        </div>
      `;
        }
					)
					.join("");

    // Fetch latest metric for each device and update UI
				devices.forEach(async (dev) => {
					try {
						const res = await fetch(
							`${API_BASE}/devices/${dev.id}/metrics/latest`,
						);
						if (!res.ok) return;
						const m = await res.json();
						const el = document.getElementById(`metric-${dev.id}`);
						if (el) {
							el.textContent = `${m.metric}: ${m.value} ${m.unit}`;
						}
					} catch (err) {
						// ignore
					}
				});

    if (state.currentUser) updateUIForRole(state.currentUser.role);
  } catch (err) {
    els.devicesContainer.innerHTML = `<p class="error-state">Error: ${err.message}</p>`;
  }
};

// ---- Activate Edge ----
window.activateEdge = async function (event, edgeId) {
	event.stopPropagation();
	if (
		!confirm(
			"Activate this edge? You'll be able to add devices once it's active.",
		)
	)
		return;

	try {
		const res = await fetch(`${API_BASE}/edges/${edgeId}/status`, {
			method: "PATCH",
			headers: { "Content-Type": "application/json" },
			body: JSON.stringify({ status: 1 }),
		});

		if (!res.ok) {
			const contentType = res.headers.get("content-type");
			let errorMsg = `HTTP ${res.status}`;
			if (contentType?.includes("application/json")) {
				const errorData = await res.json();
				errorMsg = errorData.error || errorMsg;
			} else {
				errorMsg = (await res.text()) || errorMsg;
			}
			throw new Error(errorMsg);
		}

		showToast("Edge activated successfully!", "success");
		loadEdgeDetails(edgeId, state.currentEdgeName);
	} catch (err) {
		console.error("Activation error:", err);
		showToast(err.message || "Failed to activate edge", "error");
	}
};

// ---- Delete Device ----
window.deleteDevice = async function (event, deviceId, deviceName) {
  event.stopPropagation();
  if (!confirm(`Delete device "${deviceName}"? This cannot be undone.`)) return;
  try {
    // Correct route: DELETE /api/devices/{device_id}
    const res = await fetch(`${API_BASE}/devices/${deviceId}`, {
      method: "DELETE",
    });
    if (!res.ok) throw new Error(await res.text());
    showToast(`Device "${deviceName}" deleted`);
    loadEdgeDetails(state.currentEdgeId, state.currentEdgeName);
  } catch (err) {
    showToast(err.message, "error");
  }
};

// ---- Open Device Config ----
window.openDeviceConfig = async function (id, name) {
  els.configDeviceId.value = id;
  els.configDeviceTitle.textContent = `Configure: ${name}`;
  
  // Try to load existing configuration
  try {
    const res = await fetch(`${API_BASE}/devices/${id}/config`);
    if (res.ok) {
      const cfg = await res.json();
      document.getElementById("config-protocol").value = cfg.protocol || "modbus-tcp";
      document.getElementById("config-host").value = cfg.host || "127.0.0.1";
      document.getElementById("config-port").value = cfg.port || 5020;
      document.getElementById("config-reg-addr").value = cfg.register_address || 0;
      document.getElementById("config-reg-type").value = cfg.register_type || "holding";
      document.getElementById("config-metric").value = cfg.metric || "temperature";
      document.getElementById("config-unit").value = cfg.unit || "°C";
      document.getElementById("config-aggregation").value = cfg.aggregation || "mean";
      document.getElementById("config-interval").value = cfg.sampling_interval_sec || 5;
      document.getElementById("config-reporting-interval").value = cfg.reporting_interval_sec || 30;
    } else {
      // Reset form if no config exists so it uses defaults
      els.configDeviceForm.reset();
      els.configDeviceId.value = id; // reset clears hidden inputs
    }
  } catch (err) {
    console.error("Failed to load device config:", err);
  }

  els.configDevicePanel.classList.remove("hidden");
  els.configDevicePanel.scrollIntoView({ behavior: "smooth" });
};

// ---- Sensor Details & Chart ----
window.openSensorDetails = async function(id, name, type) {
  state.currentDeviceId = id;
  els.currentSensorName.textContent = name;
  els.currentSensorType.textContent = type;
  els.sensorLatestValue.textContent = "—";
  
  els.edgeDetailsSection.classList.add("hidden");
  els.sensorDetailsSection.classList.remove("hidden");
  
  if (activeChart) {
    activeChart.destroy();
    activeChart = null;
  }
  
  try {
    const res = await fetch(`${API_BASE}/devices/${id}/history?limit=100`);
    if (res.ok) {
      const data = await res.json();
      const labels = data.map(d => new Date(d.time).toLocaleTimeString());
      const values = data.map(d => d.value);
      
      if (data.length > 0) {
        const latest = data[data.length - 1];
        els.sensorLatestValue.textContent = `${latest.value} ${latest.unit || ''}`;
      }
      
      const ctx = els.sensorChart.getContext('2d');
      activeChart = new Chart(ctx, {
        type: 'line',
        data: {
          labels: labels,
          datasets: [{
            label: data.length > 0 ? data[0].metric : 'Value',
            data: values,
            borderColor: '#2ecc71',
            backgroundColor: 'rgba(46, 204, 113, 0.1)',
            borderWidth: 2,
            tension: 0.3,
            fill: true,
            pointRadius: 2,
            pointHoverRadius: 5
          }]
        },
        options: {
          responsive: true,
          maintainAspectRatio: false,
          animation: { duration: 0 },
          scales: {
            x: { grid: { color: 'rgba(255, 255, 255, 0.05)' } },
            y: { grid: { color: 'rgba(255, 255, 255, 0.05)' } }
          },
          plugins: { legend: { display: false } }
        }
      });
    }
  } catch(err) {
    console.error("Failed to load history:", err);
  }
};

els.btnBackEdge.addEventListener("click", () => {
  els.sensorDetailsSection.classList.add("hidden");
  els.edgeDetailsSection.classList.remove("hidden");
  state.currentDeviceId = null;
  if (activeChart) {
    activeChart.destroy();
    activeChart = null;
  }
});

// ---- Polling Loop ----
setInterval(async () => {
  if (!state.currentUser) return;

  // Refresh "last seen" relative timestamps on ALL visible cards (no network call needed)
  document.querySelectorAll('[data-lastseen]').forEach(el => {
    const raw = el.getAttribute('data-lastseen');
    el.textContent = `Last seen: ${formatRelativeTime(raw)}`;
  });

  // Refresh edge status badges on dashboard
  if (!els.dashboardSection.classList.contains('hidden')) {
    document.querySelectorAll('[data-edge-id]').forEach(async card => {
      const edgeId = card.getAttribute('data-edge-id');
      try {
        const res = await fetch(`${API_BASE}/edges/${edgeId}`);
        if (!res.ok) return;
        const edge = await res.json();

        // Update the status badge (single source of truth: edge.status)
        const badge = card.querySelector('.status-badge');
        if (badge) {
          if (edge.status === 0) {
            badge.className = 'status-badge status-0';
            badge.textContent = '\u2b24 Bootstrapping';
          } else if (edge.status === 2) {
            badge.className = 'status-badge status-2';
            badge.textContent = '\u25cb Offline';
          } else {
            badge.className = 'status-badge status-1 conn-online';
            badge.textContent = '\u25cf Online';
          }
        }
        // Update last-seen text
        const tsEl = card.querySelector('[data-lastseen]');
        if (tsEl) {
          tsEl.setAttribute('data-lastseen', edge.last_seen);
          tsEl.textContent = `Last seen: ${formatRelativeTime(edge.last_seen)}`;
        }
      } catch(e) {}
    });
  }

  // Update Edge Details view if active
  if (!els.edgeDetailsSection.classList.contains("hidden") && state.currentEdgeId) {
    // Refresh device online/offline badges and last-seen
    document.querySelectorAll('[data-device-id]').forEach(async card => {
      const devId = card.getAttribute('data-device-id');
      try {
        const res = await fetch(`${API_BASE}/devices/${devId}`);
        if (!res.ok) return;
        const dev = await res.json();
        const badge = card.querySelector('.conn-badge');
        const tsEl = card.querySelector('[data-lastseen]');
        if (badge) {
          const online = isOnline(dev.last_seen);
          badge.className = `conn-badge ${online ? 'conn-online' : 'conn-offline'}`;
          badge.textContent = online ? '● Online' : '○ Offline';
        }
        if (tsEl) {
          tsEl.setAttribute('data-lastseen', dev.last_seen);
          tsEl.textContent = `Last seen: ${formatRelativeTime(dev.last_seen)}`;
        }
      } catch(e) {}
    });

    // Refresh latest metrics
    const metricSpans = document.querySelectorAll('[id^="metric-"]');
    metricSpans.forEach(async (span) => {
      const devId = span.id.replace('metric-', '');
      try {
        const res = await fetch(`${API_BASE}/devices/${devId}/metrics/latest`);
        if (res.ok && res.status === 200) {
          const m = await res.json();
          span.textContent = `${m.metric}: ${m.value} ${m.unit}`;
        }
      } catch(e) {}
    });
  }

  // Update Sensor Details chart if active
  if (!els.sensorDetailsSection.classList.contains("hidden") && state.currentDeviceId && activeChart) {
    try {
      const res = await fetch(`${API_BASE}/devices/${state.currentDeviceId}/metrics/latest`);
      if (res.ok && res.status === 200) {
        const m = await res.json();
        els.sensorLatestValue.textContent = `${m.value} ${m.unit}`;

        const timeStr = new Date(m.time).toLocaleTimeString();
        const lastLabel = activeChart.data.labels[activeChart.data.labels.length - 1];

        // Only push if time changed
        if (lastLabel !== timeStr) {
          activeChart.data.labels.push(timeStr);
          activeChart.data.datasets[0].data.push(m.value);
          if (activeChart.data.labels.length > 100) {
            activeChart.data.labels.shift();
            activeChart.data.datasets[0].data.shift();
          }
          activeChart.update();
        }
      }
    } catch(e) {}
  }
}, 5000);

// Start
init();
