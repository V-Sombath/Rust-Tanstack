import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import './App.css'
import { useState } from "react";

const API_URL = import.meta.env.VITE_API_URL || 'http://localhost:3000'

async function fetchStudent() {
  const res = await fetch(`${API_URL}/students`);
  return res.json();
}

async function createStudent(student) {
  const res = await fetch(`${API_URL}/students`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(student)
  })
  return res.json();
}


const App = () => {
  let queryClient = useQueryClient();

  const createMutation = useMutation({
    mutationFn: createStudent,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["students"] });
      clearData();
    },
  });

  const handleSubmit = (e) => {
    e.preventDefault();
    createMutation.mutate({ name, address });
  };

  const clearData = () => {
    setName("");
    setAddress("");
  }

  const [name, setName] = useState("");
  const [address, setAddress] = useState("");

  const studentsQuery = {
    queryKey: ["students"],
    queryFn: fetchStudent,
    staleTime: 30_000,
  };

  const {
    data: students,
    isLoading,
    error,
  } = useQuery(
    studentsQuery
  )
  return (
    <>
      <form action="add-student" onSubmit={handleSubmit}>
        <label htmlFor="studentName">Student Name</label>
        <input
          type="text"
          placeholder='Studen tName'
          value={name}
          onChange={(e) => setName(e.target.value)}
          required
        />
        <label htmlFor="studentAddress">Student Address</label>
        <input
          type="text"
          placeholder='Student Address'
          value={address}
          onChange={(e) => setAddress(e.target.value)}
          required
        />

        <button type="submit" disabled={createMutation.isPending}>{createMutation.isPending ? "Creating..." : "Create Student"}</button>
        <button onClick={clearData}>Clear</button>
      </form>

      <div>
        {isLoading && <p>Loading Student...</p>}
        {error && <p>Error...</p>}
        <table>
          <thead>
            <tr>
              <th>NO</th>
              <th>ID</th>
              <th>Name</th>
              <th>Address</th>
              <th>Action</th>
            </tr>
          </thead>
          <tbody>
            {students && students.map((student, index) => (
              <tr key={student.id}>
                <td>{index + 1}</td>
                <td>{student.id}</td>
                <td>{student.name}</td>
                <td>{student.address}</td>
                <td>
                  <button>Edit</button>
                  <button>Delete</button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        <button onClick={() => queryClient.fetchQuery(studentsQuery)}>Refetch Data</button>
      </div>
    </>
  )
}

export default App