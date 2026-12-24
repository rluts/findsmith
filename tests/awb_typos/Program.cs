// Runs AWB's typo fixing for the live test in src/typos/live_test.rs.
// Arguments: <typo list file> <text file>. Prints the result and timings as JSON.
using System.Diagnostics;
using System.Text.Encodings.Web;
using System.Text.Json;
using WikiFunctions;
using WikiFunctions.Parse;

Tools.TypoListPath = args[0];
var watch = Stopwatch.StartNew();
var typos = new RegExTypoFix(false);
double loadSeconds = watch.Elapsed.TotalSeconds;
if (!typos.TyposLoaded)
    throw new Exception("AWB did not load the typo list");

string input = File.ReadAllText(args[1]);
watch.Restart();
string text = typos.PerformTypoFixes(input, out _, out string summary, "Sample");
double fixSeconds = watch.Elapsed.TotalSeconds;
Console.OutputEncoding = new System.Text.UTF8Encoding(false);
Console.Out.Write(JsonSerializer.Serialize(new
{
    load_seconds = loadSeconds,
    fix_seconds = fixSeconds,
    rules = typos.TypoCount,
    text,
    summary,
    stats = typos.GetStatistics().Select(s => new { find = s.Find, total = s.Total, self_matches = s.SelfMatches }),
}, new JsonSerializerOptions { Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping }));
