interface RecordEntry {
  status: string;
}

function main(): void {
  const registry = new Map<string, RecordEntry>();
  registry.set("job-1", { status: "queued" });

  registry.set("job-1", { status: "reassigned" });

  const editor = registry.get("job-1");
  if (editor) {
    editor.status = "done";
  }
  console.log(`current=${registry.get("job-1")?.status}`);
}

main();
