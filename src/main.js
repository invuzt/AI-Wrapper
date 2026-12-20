import { invoke } from "@tauri-apps/api/core";

const $ = (id) => document.getElementById(id);
const url = () => $("url").value.trim().replace(/\/$/, "");
const status = (s) => ($("status").textContent = s);

let session = "";

$("connect").onclick = async () => {
  try {
    session = await invoke("create_session", { url: url() });
    status("Sesi: " + session);
  } catch (e) {
    status("Gagal buat sesi: " + e);
  }
};

$("send").onclick = async () => {
  if (!session) return status("Buat sesi dulu.");
  try {
    await invoke("send_prompt", {
      url: url(),
      session,
      text: $("prompt").value,
    });
    status("Prompt terkirim. Tunggu agent, lalu Baca balasan.");
  } catch (e) {
    status("Gagal kirim: " + e);
  }
};

$("read").onclick = async () => {
  if (!session) return status("Buat sesi dulu.");
  try {
    $("reply").textContent = await invoke("read_messages", {
      url: url(),
      session,
    });
    status("Balasan terbaru diambil.");
  } catch (e) {
    status("Gagal baca: " + e);
  }
};
