const order = (entries) => {
  entries.reverse();
};

function newest(entries) {
  order(entries);
  return entries[0];
}

function summary(log) {
  const latest = newest(log);
  return `${latest} of ${log.length}, oldest ${log[0]}`;
}

module.exports = { summary };
