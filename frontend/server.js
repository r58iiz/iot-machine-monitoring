const express = require("express");
const { createProxyMiddleware } = require("http-proxy-middleware");
const path = require("node:path");

const app = express();

const PORT = process.env.PORT || 3000;
const BACKEND_URL = process.env.BACKEND_URL || "http://127.0.0.1";
const BACKEND_PORT = process.env.BACKEND_PORT || "8080";
const API_TARGET = `${BACKEND_URL}:${BACKEND_PORT}`;

app.use(express.static(path.join(__dirname, "public")));

app.use(
	"/api",
	createProxyMiddleware({
		target: API_TARGET,
		changeOrigin: true,
		pathRewrite: {
			"^/api": "",
		},
	}),
);

app.get("/", (req, res) => {
	res.sendFile(path.join(__dirname, "public", "index.html"));
});

app.listen(PORT, "0.0.0.0", () => {
	console.log(`Frontend server is running at http://0.0.0.0:${PORT}`);

	console.log(`Proxying /api to ${API_TARGET}`);
});
