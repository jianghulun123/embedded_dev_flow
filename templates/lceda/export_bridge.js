// 桥接导出: 网表(Protel2) + BOM(CSV/TSV) 落盘, 供外部仿真与 flow-check 对账。
// args: { dir: "工程目录绝对路径(正斜杠, 须在 APP_PROJECT_DIR 内)", name: "板名" }
//   lceda-pro invoke --session $S --code-file export_bridge.js --args '{"dir":"...","name":"MyBoard"}'
// 导出前必须等画布与源数据一致, 否则网表可能是旧的。
const { dir, name } = __CLI__.args;
await eda.sch_Document.waitForAllDocsConsistent({ timeoutMs: 60000 });

const net = await eda.sch_ManufactureData.getNetlistFile(name + '_NET', 'Protel2');
const netText = await net.text();
await eda.sys_FileSystem.saveFileToFileSystem(dir + name + '.net', new Blob([netText], { type: 'text/plain' }));

const bom = await eda.sch_ManufactureData.getBomFile('BOM', 'csv');
const bomText = await bom.text();
await eda.sys_FileSystem.saveFileToFileSystem(dir + 'bom.csv', new Blob([bomText], { type: 'text/csv' }));

return { netBytes: netText.length, bomBytes: bomText.length, dir };
