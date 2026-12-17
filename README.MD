# Marker Parser
Hi there, I grew tired of manually turning my davinci resolve markers into YouTube timestamps, so I built this little Rust tool for two reasins.
1. Force myself to learn more Rust
2. Build an actually useful tool to ease some annoyance.

This has been produced with 0 AI to ensure I'm actually learning the language. 

# How To Use
The basics of the use case here is to use markers in Davinci resolve and generate YouTube timestamps for a description that extract the marker times and the descriptions.
Say you have two markers: 
- One at 00:04:37:8 with the description "Essay Start"
- The second at 00:23:32:12 with the description "Outro"

For YouTube timestamps that looks like:  
04:37 Essay Start  
23:32 Outro  

Marker Parser specifically uses the Index's "Export Edit Index" function which produces a csv file of the edit pages index.
First make sure you're on the Edit page of davinci
Then click Index towards the upper left to open the Edit Index box and open its context menu with the three dots in the upper right
![edit scene guide](./assets/EditScene.png)
Now select show markers and select whichever color of marker you are using for key timestamps
![select marker color](./assets/SelectYourMarkerColor.png)
The final step in davinci is to open the Edit Index context menu again and select Export Edit Index. Now save that csv wherever you like, preferably in the same folder as your compiled Marker Parser executable
![export edit index](./assets/ExportEditIndex.png)
Once you have your csv you can generate your YouTube timestamps with Marker Parser in one of two ways:
### File Path
This is the cleanest method, simply run `cargo run -- -t <TARGET>` or if you use the latest release binary `markerparser -t <filepath>`
### Paste Raw csv Text
Open the csv, copy the entire file's text content to your clip board then run `cargo run` or if you use the latest release `markerparser`. The program will prompt for your paste, once the whole thing has been pasted type `end` and hit enter.  
<br/>
The end result for either should be an output file called `results.txt` which holds your parsed YouTube timestamps.

Now that we use the clap crate you can use the -h or --help argument to get a rundown of the options available to you with markerparser
