// A real one: trusting the shape of an SNS event
const msg = JSON.parse(event.Records[0].Sns.Message);
// throws if Records is empty, or Sns is missing, or...

// RIGHT: optional chaining + validate before parse
const raw = event?.Records?.[0]?.Sns?.Message;
if (typeof raw !== "string") throw new Error("bad event shape");
const msg = JSON.parse(raw);