// PCB 自动布线(极速引擎 optimization:2) + 轮询作业 + DRC 复核。
// 前置: PCB 文档已打开就绪, 板框已画, 已 importChanges 导入原理图变更。
// 超时/失败会丢弃已算几何, 只有 state==='completed' 才提交。
async function runAutoJob(start) {
  const { jobId } = await start();
  for (;;) {
    const status = await eda.pcb_Document.getAutoJobStatus(jobId);
    if (!status) throw new Error(`auto job ${jobId} not found`);
    if (['completed', 'failed', 'canceled'].includes(status.state)) {
      return { jobId, status, log: await eda.pcb_Document.getAutoJobLog(jobId) };
    }
    await new Promise((resolve, reject) => {
      if (!eda.sys_Timer.setTimeoutTimer(`poll-${jobId}`, 1000, resolve)) {
        reject(new Error('failed to schedule poll'));
      }
    });
  }
}
const route = await runAutoJob(() => eda.pcb_Document.startAutoRouting({ optimization: 2 }));
const drcPassed = route.status.state === 'completed'
  ? await eda.pcb_Drc.check(true, false, false)
  : false;
if (drcPassed) await eda.pcb_Document.save();
return { routeState: route.status.state, progress: route.status.progress, drcPassed };
