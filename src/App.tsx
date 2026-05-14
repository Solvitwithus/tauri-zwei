import { useEffect, useCallback, useState } from "react";
import { access } from "./components/access";

function App() {
  const { storeMovements } = access();

  const [data, setData] = useState<any[]>([]);

  // Fetch data only once on component mount
  useEffect(() => {
    const fetchData = async () => {
      try {
        console.log("Fetching store movements...");
        const response = await storeMovements();
        console.log("Response received:", response);
        
        // Response should now be an array
        const dataArray = Array.isArray(response) ? response : [];
        console.log("Data array:", dataArray);
        setData(dataArray);
        
        if (dataArray.length === 0) {
          console.warn("No data in array");
        }
      } catch (e: any) {
        console.error("An error occurred:", e);
      }
    };

    fetchData();
  }, []); // Empty dependency array = run only once on mount

  return (
    <div className="p-4">
      <h1>Store Movements</h1>

    {data.length === 0 ? (
  <div style={{ padding: "10px", color: "gray" }}>
    No data available
  </div>
) : (
  data.map((item, index) => (
    <div
      key={index}
      style={{
        border: "1px solid #ccc",
        padding: "10px",
        color: "red",
        marginBottom: "10px",
        borderRadius: "8px",
      }}
    >
      <p>
        <strong>Type:</strong> {item.type}
      </p>

      <p>
        <strong>Transaction No:</strong> {item.trans_no}
      </p>

      <p>
        <strong>Quantity:</strong> {item.qty}
      </p>

      <p>
        <strong>Counter Party:</strong>{" "}
        {item.counter_party?.trim() || "N/A"}
      </p>
    </div>
  ))
)}
    </div>
  );
}

export default App;