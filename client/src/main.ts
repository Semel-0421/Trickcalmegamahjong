import init, { engine_version } from "./wasm/engine_wasm.js";
import { FAN_NOTICE } from "./notice";

await init();
const app = document.querySelector<HTMLDivElement>("#app")!;
app.innerHTML = `<h1>트릭컬 판타지 마작 대전</h1><p>엔진 버전 ${engine_version()}</p><footer></footer>`;
app.querySelector("footer")!.textContent = FAN_NOTICE;
